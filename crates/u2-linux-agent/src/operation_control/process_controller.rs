//! Manual worker startup, readiness, durable ownership, and graceful stop.
use super::process_identity::ProcessIdentity;
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    os::fd::AsRawFd,
    os::unix::{
        fs::{MetadataExt, OpenOptionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const STOP_SIGNAL: i32 = libc::SIGUSR1;
static STOP_REQUESTED: AtomicBool = AtomicBool::new(false);

extern "C" fn mark_stop_requested(_: libc::c_int) {
    STOP_REQUESTED.store(true, Ordering::Relaxed);
}

fn install_stop_signal_handler() -> Result<(), ControllerError> {
    let handler = mark_stop_requested as *const () as libc::sighandler_t;
    // SAFETY: handler is an extern-C function with the required signal-handler ABI.
    if unsafe { libc::signal(STOP_SIGNAL, handler) } == libc::SIG_ERR {
        return Err(ControllerError::Unknown);
    }
    STOP_REQUESTED.store(false, Ordering::Relaxed);
    Ok(())
}

pub const READINESS_WINDOW: Duration = Duration::from_secs(30);
const STATE_NAME: &str = "background-process-state";
const HISTORY_NAME: &str = "background-process-history";
const OPERATION_LOCK: &str = ".background-process-lock";
const NOFOLLOW: i32 = 0o400000;

#[derive(Debug, Eq, PartialEq)]
pub enum ControllerError {
    Unknown,
    Busy,
    AlreadyStopped,
    Spawn,
    Readiness,
    Identity,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum StartDecision {
    Pending,
    Ready,
    Failed,
}
fn readiness_decision(
    receipt_valid: bool,
    elapsed: Duration,
    exited: bool,
    live: bool,
) -> StartDecision {
    if exited {
        return StartDecision::Failed;
    }
    if receipt_valid && elapsed <= READINESS_WINDOW && live {
        return StartDecision::Ready;
    }
    if elapsed >= READINESS_WINDOW {
        return StartDecision::Failed;
    }
    StartDecision::Pending
}

pub fn start(
    executable: &Path,
    state_dir: &Path,
    installation_id: &str,
) -> Result<ProcessIdentity, ControllerError> {
    secure_dir(state_dir)?;
    let _operation_lock = lock_operation(state_dir)?;
    let state = state_dir.join(STATE_NAME);
    if path_exists(&state)? {
        return Err(ControllerError::Busy);
    }
    if path_exists(&state_dir.join(HISTORY_NAME))? {
        removal_is_safe_locked(state_dir, installation_id)?;
    }
    let attempt = new_id();
    let nonce = new_id();
    write_history(state_dir, &format!("PENDING|{installation_id}|{attempt}"))?;
    let ready_path = state_dir.join(format!("ready-{attempt}"));
    let stop_path = state_dir.join(format!("stop-{attempt}"));
    let listener = match UnixListener::bind(&ready_path) {
        Ok(listener) => listener,
        Err(_) => {
            record_failed_attempt(state_dir, installation_id, &attempt)?;
            return Err(ControllerError::Unknown);
        }
    };
    if listener.set_nonblocking(true).is_err() {
        let _ = fs::remove_file(&ready_path);
        record_failed_attempt(state_dir, installation_id, &attempt)?;
        return Err(ControllerError::Unknown);
    }
    let mut child = match Command::new(executable)
        .args([
            "__worker",
            installation_id,
            &attempt,
            &nonce,
            ready_path.to_str().ok_or(ControllerError::Unknown)?,
            stop_path.to_str().ok_or(ControllerError::Unknown)?,
            state_dir.to_str().ok_or(ControllerError::Unknown)?,
        ])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(_) => {
            let _ = fs::remove_file(&ready_path);
            record_failed_attempt(state_dir, installation_id, &attempt)?;
            return Err(ControllerError::Spawn);
        }
    };
    let deadline = Instant::now() + READINESS_WINDOW;
    let identity =
        match ProcessIdentity::from_child(&child, installation_id.into(), attempt.clone()) {
            Ok(identity) => identity,
            Err(_) => return Err(ControllerError::Identity),
        };
    let installed = match fs::metadata(executable) {
        Ok(installed) => installed,
        Err(_) => return Err(ControllerError::Identity),
    };
    if (installed.dev(), installed.ino()) != (identity.executable_device, identity.executable_inode)
    {
        return Err(ControllerError::Identity);
    }
    let receipt_result = loop {
        if child
            .try_wait()
            .map_err(|_| ControllerError::Unknown)?
            .is_some()
        {
            break Err(ControllerError::Readiness);
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let message = match read_readiness_receipt(&mut stream, deadline) {
                    Ok(message) => message,
                    Err(_) => break Err(ControllerError::Readiness),
                };
                let expected = format!("READY|{installation_id}|{attempt}|{nonce}|{}", child.id());
                if message != expected
                    || readiness_decision(
                        true,
                        Instant::now().duration_since(deadline - READINESS_WINDOW),
                        false,
                        true,
                    ) != StartDecision::Ready
                {
                    break Err(ControllerError::Readiness);
                }
                break Ok(message);
            }
            Err(error)
                if error.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < deadline =>
            {
                thread::sleep(Duration::from_millis(10))
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                break Err(ControllerError::Readiness);
            }
            Err(_) => break Err(ControllerError::Readiness),
        }
    };
    let receipt = match receipt_result {
        Ok(receipt) => receipt,
        Err(error) => {
            if confirm_failed_attempt(
                &mut child,
                &identity,
                state_dir,
                installation_id,
                &attempt,
                &ready_path,
                &stop_path,
            ) {
                return Err(error);
            }
            return Err(ControllerError::Unknown);
        }
    };
    if child
        .try_wait()
        .map_err(|_| ControllerError::Unknown)?
        .is_some()
    {
        record_failed_attempt(state_dir, installation_id, &attempt)?;
        cleanup_attempt_sockets(&ready_path, &stop_path);
        return Err(ControllerError::Readiness);
    }
    if !identity.matches_live_process() {
        return Err(ControllerError::Unknown);
    }
    persist(state_dir, &identity, &nonce, &stop_path, &receipt)?;
    if child
        .try_wait()
        .map_err(|_| ControllerError::Unknown)?
        .is_some()
    {
        let _ = fs::remove_file(state_dir.join(STATE_NAME));
        record_failed_attempt(state_dir, installation_id, &attempt)?;
        cleanup_attempt_sockets(&ready_path, &stop_path);
        return Err(ControllerError::Readiness);
    }
    if !identity.matches_live_process() {
        return Err(ControllerError::Unknown);
    }
    let _ = fs::remove_file(ready_path);
    Ok(identity)
}

fn read_readiness_receipt(stream: &mut UnixStream, deadline: Instant) -> std::io::Result<String> {
    let remaining = deadline.saturating_duration_since(Instant::now());
    if remaining.is_zero() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "readiness deadline elapsed",
        ));
    }
    stream.set_read_timeout(Some(remaining))?;
    let mut message = String::new();
    stream.read_to_string(&mut message)?;
    if Instant::now() > deadline {
        return Err(std::io::Error::new(
            std::io::ErrorKind::TimedOut,
            "readiness deadline elapsed",
        ));
    }
    Ok(message)
}

fn confirm_failed_attempt(
    child: &mut std::process::Child,
    identity: &ProcessIdentity,
    state_dir: &Path,
    installation_id: &str,
    attempt: &str,
    ready_path: &Path,
    stop_path: &Path,
) -> bool {
    if matches!(child.try_wait(), Ok(Some(_))) {
        return record_failed_attempt(state_dir, installation_id, attempt).is_ok();
    }
    if identity.signal_verified(libc::SIGTERM).is_err() {
        return false;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => {
                let recorded = record_failed_attempt(state_dir, installation_id, attempt).is_ok();
                if recorded {
                    cleanup_attempt_sockets(ready_path, stop_path);
                }
                return recorded;
            }
            Ok(None) if Instant::now() < deadline => thread::sleep(Duration::from_millis(10)),
            _ => return false,
        }
    }
}

fn record_failed_attempt(
    dir: &Path,
    installation_id: &str,
    attempt: &str,
) -> Result<(), ControllerError> {
    write_history(dir, &format!("FAILED|{installation_id}|{attempt}"))
}

fn cleanup_attempt_sockets(ready_path: &Path, stop_path: &Path) {
    let _ = fs::remove_file(ready_path);
    let _ = fs::remove_file(stop_path);
}

pub fn worker(
    installation_id: &str,
    attempt: &str,
    nonce: &str,
    ready: &Path,
    stop: &Path,
    state_dir: &Path,
) -> Result<(), ControllerError> {
    secure_dir(state_dir)?;
    let listener = UnixListener::bind(stop).map_err(|_| ControllerError::Unknown)?;
    listener
        .set_nonblocking(true)
        .map_err(|_| ControllerError::Unknown)?;
    install_stop_signal_handler()?;
    let mut stream = UnixStream::connect(ready).map_err(|_| ControllerError::Readiness)?;
    write!(
        stream,
        "READY|{installation_id}|{attempt}|{nonce}|{}",
        std::process::id()
    )
    .map_err(|_| ControllerError::Readiness)?;
    drop(stream);
    loop {
        if STOP_REQUESTED.swap(false, Ordering::Relaxed) {
            break;
        }
        match listener.accept() {
            Ok((mut stream, _)) => {
                let mut message = String::new();
                stream
                    .read_to_string(&mut message)
                    .map_err(|_| ControllerError::Unknown)?;
                if message != format!("STOP|{installation_id}|{attempt}|{nonce}") {
                    return Err(ControllerError::Unknown);
                }
                break;
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return Err(ControllerError::Unknown),
        }
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(state_dir.join(format!("stopped-{attempt}")))
        .map_err(|_| ControllerError::Unknown)?;
    file.write_all(format!("STOPPED|{installation_id}|{attempt}").as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|_| ControllerError::Unknown)?;
    File::open(state_dir)
        .and_then(|dir| dir.sync_all())
        .map_err(|_| ControllerError::Unknown)
}

pub fn stop(state_dir: &Path) -> Result<(), ControllerError> {
    secure_dir(state_dir)?;
    let _operation_lock = lock_operation(state_dir)?;
    let (identity, _nonce, socket) = match read_state(state_dir) {
        Ok(state) => state,
        Err(_) if confirmed_stopped(state_dir)? => return Err(ControllerError::AlreadyStopped),
        Err(error) => return Err(error),
    };
    if stopped_receipt_matches(state_dir, &identity)? && confirmed_absent(identity.pid)? {
        fs::remove_file(state_dir.join(STATE_NAME)).map_err(|_| ControllerError::Unknown)?;
        let _ = fs::remove_file(socket);
        return Ok(());
    }
    if removal_is_safe_locked(state_dir, &identity.installation_id) != Err(ControllerError::Busy) {
        return Err(ControllerError::Unknown);
    }
    identity
        .signal_verified(STOP_SIGNAL)
        .map_err(|_| ControllerError::Identity)?;
    let stopped = state_dir.join(format!("stopped-{}", identity.attempt_id));
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if fs::read_to_string(&stopped).ok().as_deref()
            == Some(
                format!(
                    "STOPPED|{}|{}",
                    identity.installation_id, identity.attempt_id
                )
                .as_str(),
            )
            && confirmed_absent(identity.pid)?
        {
            break;
        }
        if Instant::now() >= deadline {
            return Err(ControllerError::Unknown);
        }
        thread::sleep(Duration::from_millis(10));
    }
    fs::remove_file(state_dir.join(STATE_NAME)).map_err(|_| ControllerError::Unknown)?;
    let _ = fs::remove_file(socket);
    Ok(())
}

fn persist(
    dir: &Path,
    id: &ProcessIdentity,
    nonce: &str,
    socket: &Path,
    receipt: &str,
) -> Result<(), ControllerError> {
    let temp = dir.join(".background-process-state-writing");
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)
        .map_err(|_| ControllerError::Unknown)?;
    let body = format!(
        "{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n",
        id.boot_id,
        id.pid,
        id.start_time,
        id.executable_device,
        id.executable_inode,
        id.installation_id,
        id.attempt_id,
        nonce,
        socket.display(),
        receipt
    );
    file.write_all(body.as_bytes())
        .and_then(|()| file.sync_all())
        .map_err(|_| ControllerError::Unknown)?;
    fs::rename(temp, dir.join(STATE_NAME)).map_err(|_| ControllerError::Unknown)?;
    File::open(dir)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| ControllerError::Unknown)?;
    write_history(
        dir,
        &format!(
            "STARTED|{}|{}|{}",
            id.installation_id, id.attempt_id, id.pid
        ),
    )?;
    Ok(())
}
fn read_state(dir: &Path) -> Result<(ProcessIdentity, String, PathBuf), ControllerError> {
    let path = dir.join(STATE_NAME);
    let owner = fs::symlink_metadata(dir)
        .map_err(|_| ControllerError::Unknown)?
        .uid();
    let l = read_private(&path, owner)?
        .lines()
        .map(str::to_owned)
        .collect::<Vec<_>>();
    if l.len() != 10 {
        return Err(ControllerError::Unknown);
    }
    let n = |i: usize| l[i].parse::<u64>().map_err(|_| ControllerError::Unknown);
    let id = ProcessIdentity {
        boot_id: l[0].clone(),
        pid: n(1)? as u32,
        start_time: n(2)?,
        executable_device: n(3)?,
        executable_inode: n(4)?,
        installation_id: l[5].clone(),
        attempt_id: l[6].clone(),
    };
    if l[9]
        != format!(
            "READY|{}|{}|{}|{}",
            id.installation_id, id.attempt_id, l[7], id.pid
        )
    {
        return Err(ControllerError::Unknown);
    }
    Ok((id, l[7].clone(), PathBuf::from(&l[8])))
}
fn secure_dir(dir: &Path) -> Result<(), ControllerError> {
    let m = fs::symlink_metadata(dir).map_err(|_| ControllerError::Unknown)?;
    let uid = unsafe { libc::geteuid() };
    if !m.is_dir() || (m.uid() != uid && uid != 0) || m.mode() & 0o777 != 0o700 {
        return Err(ControllerError::Unknown);
    }
    Ok(())
}
pub fn removal_is_safe(dir: &Path, installation_id: &str) -> Result<(), ControllerError> {
    secure_dir(dir)?;
    let _operation_lock = lock_operation(dir)?;
    removal_is_safe_locked(dir, installation_id)
}

fn removal_is_safe_locked(dir: &Path, installation_id: &str) -> Result<(), ControllerError> {
    secure_dir(dir)?;
    let history = dir.join(HISTORY_NAME);
    let state = dir.join(STATE_NAME);
    if !path_exists(&history)? {
        if path_exists(&state)? {
            return Err(ControllerError::Unknown);
        }
        return Ok(());
    }
    let owner = fs::symlink_metadata(dir)
        .map_err(|_| ControllerError::Unknown)?
        .uid();
    let content = read_private(&history, owner)?;
    let fields = content.split('|').collect::<Vec<_>>();
    if fields.len() == 3 && fields[0] == "FAILED" && fields[1] == installation_id {
        return if path_exists(&state)? {
            Err(ControllerError::Unknown)
        } else {
            Ok(())
        };
    }
    if fields.len() != 4 || fields[0] != "STARTED" || fields[1] != installation_id {
        return Err(ControllerError::Unknown);
    }
    if !path_exists(&state)? {
        let stopped = read_private(&dir.join(format!("stopped-{}", fields[2])), owner)?;
        if stopped != format!("STOPPED|{installation_id}|{}", fields[2])
            || !confirmed_absent(fields[3].parse().map_err(|_| ControllerError::Unknown)?)?
        {
            return Err(ControllerError::Unknown);
        }
        return Ok(());
    }
    let (identity, _, _) = read_state(dir)?;
    if identity.installation_id != installation_id || identity.attempt_id != fields[2] {
        return Err(ControllerError::Unknown);
    }
    let _handle = identity
        .verified_pidfd()
        .map_err(|_| ControllerError::Unknown)?;
    Err(ControllerError::Busy)
}

fn stopped_receipt_matches(
    dir: &Path,
    identity: &ProcessIdentity,
) -> Result<bool, ControllerError> {
    let owner = fs::symlink_metadata(dir)
        .map_err(|_| ControllerError::Unknown)?
        .uid();
    match read_private(&dir.join(format!("stopped-{}", identity.attempt_id)), owner) {
        Ok(receipt) => Ok(receipt
            == format!(
                "STOPPED|{}|{}",
                identity.installation_id, identity.attempt_id
            )),
        Err(ControllerError::Unknown)
            if !path_exists(&dir.join(format!("stopped-{}", identity.attempt_id)))? =>
        {
            Ok(false)
        }
        Err(error) => Err(error),
    }
}

fn lock_operation(dir: &Path) -> Result<File, ControllerError> {
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .mode(0o600)
        .custom_flags(NOFOLLOW)
        .open(dir.join(OPERATION_LOCK))
        .map_err(|_| ControllerError::Unknown)?;
    let directory_owner = fs::symlink_metadata(dir)
        .map_err(|_| ControllerError::Unknown)?
        .uid();
    let metadata = lock.metadata().map_err(|_| ControllerError::Unknown)?;
    if !metadata.is_file() || metadata.uid() != directory_owner || metadata.mode() & 0o777 != 0o600
    {
        return Err(ControllerError::Unknown);
    }
    // SAFETY: flock receives a live descriptor owned by `lock`; the kernel holds
    // the exclusive lock until this File is dropped.
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX) } != 0 {
        return Err(ControllerError::Unknown);
    }
    Ok(lock)
}
fn new_id() -> String {
    format!(
        "{:x}-{:x}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    )
}
fn write_history(dir: &Path, value: &str) -> Result<(), ControllerError> {
    let temp = dir.join(".background-history-writing");
    remove_stale_private_temp(dir, &temp)?;
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&temp)
        .map_err(|_| ControllerError::Unknown)?;
    f.write_all(value.as_bytes())
        .and_then(|()| f.sync_all())
        .map_err(|_| ControllerError::Unknown)?;
    fs::rename(temp, dir.join(HISTORY_NAME)).map_err(|_| ControllerError::Unknown)?;
    File::open(dir)
        .and_then(|directory| directory.sync_all())
        .map_err(|_| ControllerError::Unknown)
}
fn remove_stale_private_temp(dir: &Path, path: &Path) -> Result<(), ControllerError> {
    let owner = fs::symlink_metadata(dir)
        .map_err(|_| ControllerError::Unknown)?
        .uid();
    match fs::symlink_metadata(path) {
        Ok(metadata)
            if metadata.is_file()
                && metadata.uid() == owner
                && metadata.mode() & 0o777 == 0o600 =>
        {
            fs::remove_file(path).map_err(|_| ControllerError::Unknown)
        }
        Ok(_) => Err(ControllerError::Unknown),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(ControllerError::Unknown),
    }
}
fn path_exists(path: &Path) -> Result<bool, ControllerError> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(ControllerError::Unknown),
    }
}
fn read_private(path: &Path, owner: u32) -> Result<String, ControllerError> {
    let mut file = OpenOptions::new()
        .read(true)
        .custom_flags(NOFOLLOW)
        .open(path)
        .map_err(|_| ControllerError::Unknown)?;
    let metadata = file.metadata().map_err(|_| ControllerError::Unknown)?;
    if !metadata.is_file() || metadata.uid() != owner || metadata.mode() & 0o777 != 0o600 {
        return Err(ControllerError::Unknown);
    }
    let mut content = String::new();
    file.read_to_string(&mut content)
        .map_err(|_| ControllerError::Unknown)?;
    Ok(content)
}
fn confirmed_absent(pid: u32) -> Result<bool, ControllerError> {
    match fs::symlink_metadata(format!("/proc/{pid}")) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Ok(_) => {
            let stat = fs::read_to_string(format!("/proc/{pid}/stat"))
                .map_err(|_| ControllerError::Unknown)?;
            let close = stat.rfind(')').ok_or(ControllerError::Unknown)?;
            Ok(stat[close + 1..].split_whitespace().next() == Some("Z"))
        }
        Err(_) => Err(ControllerError::Unknown),
    }
}

fn confirmed_stopped(dir: &Path) -> Result<bool, ControllerError> {
    if path_exists(&dir.join(STATE_NAME))? {
        return Ok(false);
    }
    let owner = fs::symlink_metadata(dir)
        .map_err(|_| ControllerError::Unknown)?
        .uid();
    let history = match read_private(&dir.join(HISTORY_NAME), owner) {
        Ok(value) => value,
        Err(ControllerError::Unknown) if !path_exists(&dir.join(HISTORY_NAME))? => {
            return Ok(false);
        }
        Err(error) => return Err(error),
    };
    let fields = history.split('|').collect::<Vec<_>>();
    if fields.len() != 4 || fields[0] != "STARTED" {
        return Err(ControllerError::Unknown);
    }
    let stopped = read_private(&dir.join(format!("stopped-{}", fields[2])), owner)?;
    Ok(stopped == format!("STOPPED|{}|{}", fields[1], fields[2])
        && confirmed_absent(fields[3].parse().map_err(|_| ControllerError::Unknown)?)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;
    use std::os::unix::net::UnixStream;
    struct Temp(PathBuf);
    impl Temp {
        fn new() -> Self {
            let p = std::env::temp_dir().join(format!(
                "gta-process-{}-{}",
                std::process::id(),
                new_id()
            ));
            fs::create_dir(&p).unwrap();
            fs::set_permissions(&p, fs::Permissions::from_mode(0o700)).unwrap();
            Self(p)
        }
    }
    impl Drop for Temp {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }
    #[test]
    fn confirmed_never_started_install_can_be_removed() {
        let t = Temp::new();
        assert_eq!(removal_is_safe(&t.0, "install"), Ok(()));
    }
    #[test]
    fn pending_or_lost_running_state_blocks_removal() {
        let t = Temp::new();
        write_history(&t.0, "PENDING|install|attempt").unwrap();
        assert!(matches!(
            removal_is_safe(&t.0, "install"),
            Err(ControllerError::Unknown)
        ));
    }
    #[test]
    fn normal_stopped_receipt_allows_removal_and_preserves_history() {
        let t = Temp::new();
        write_history(&t.0, "STARTED|install|attempt|4294967295").unwrap();
        fs::write(t.0.join("stopped-attempt"), "STOPPED|install|attempt").unwrap();
        fs::set_permissions(
            t.0.join("stopped-attempt"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        assert_eq!(removal_is_safe(&t.0, "install"), Ok(()));
        assert!(t.0.join(HISTORY_NAME).exists());
    }
    #[test]
    fn confirmed_stopped_history_is_distinct_from_missing_history() {
        let t = Temp::new();
        assert_eq!(confirmed_stopped(&t.0), Ok(false));
        write_history(&t.0, "STARTED|install|attempt|4294967295").unwrap();
        fs::write(t.0.join("stopped-attempt"), "STOPPED|install|attempt").unwrap();
        fs::set_permissions(
            t.0.join("stopped-attempt"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();
        assert_eq!(confirmed_stopped(&t.0), Ok(true));
    }
    #[test]
    fn wrong_install_binding_blocks_removal() {
        let t = Temp::new();
        write_history(&t.0, "STARTED|other|attempt|4294967295").unwrap();
        assert!(matches!(
            removal_is_safe(&t.0, "install"),
            Err(ControllerError::Unknown)
        ));
    }
    #[test]
    fn history_replaces_an_interrupted_temp_without_losing_the_last_committed_value() {
        let t = Temp::new();
        write_history(&t.0, "STARTED|install|older-attempt|123").unwrap();
        fs::write(t.0.join(".background-history-writing"), "PENDING|partial").unwrap();
        fs::set_permissions(
            t.0.join(".background-history-writing"),
            fs::Permissions::from_mode(0o600),
        )
        .unwrap();

        write_history(&t.0, "STARTED|install|newer-attempt|456").unwrap();

        assert_eq!(
            fs::read_to_string(t.0.join(HISTORY_NAME)).unwrap(),
            "STARTED|install|newer-attempt|456"
        );
        assert!(!t.0.join(".background-history-writing").exists());
    }
    #[test]
    fn broken_state_symlink_and_unsafe_history_permissions_block_removal() {
        use std::os::unix::fs::symlink;
        let t = Temp::new();
        symlink(t.0.join("missing-target"), t.0.join(STATE_NAME)).unwrap();
        assert!(matches!(
            removal_is_safe(&t.0, "install"),
            Err(ControllerError::Unknown)
        ));
        fs::remove_file(t.0.join(STATE_NAME)).unwrap();
        write_history(&t.0, "STARTED|install|attempt|4294967295").unwrap();
        fs::set_permissions(t.0.join(HISTORY_NAME), fs::Permissions::from_mode(0o644)).unwrap();
        assert!(matches!(
            removal_is_safe(&t.0, "install"),
            Err(ControllerError::Unknown)
        ));
    }
    #[test]
    fn readiness_deadline_and_exit_precedence_are_enforced() {
        assert_eq!(
            readiness_decision(false, Duration::from_secs(29), false, false),
            StartDecision::Pending
        );
        assert_eq!(
            readiness_decision(true, Duration::from_secs(30), false, true),
            StartDecision::Ready
        );
        assert_eq!(
            readiness_decision(true, Duration::from_secs(30), true, true),
            StartDecision::Failed
        );
        assert_eq!(
            readiness_decision(false, READINESS_WINDOW, false, false),
            StartDecision::Failed
        );
    }

    #[test]
    fn readiness_receipt_read_is_bounded_when_peer_keeps_stream_open() {
        let (mut reader, mut writer) = UnixStream::pair().unwrap();
        writer.write_all(b"READY|partial").unwrap();
        let deadline = Instant::now() + Duration::from_millis(40);
        let started = Instant::now();

        let result = read_readiness_receipt(&mut reader, deadline);

        assert!(
            result.is_err(),
            "an incomplete open receipt must fail closed"
        );
        assert!(started.elapsed() < Duration::from_millis(500));
        drop(writer);
    }
}
