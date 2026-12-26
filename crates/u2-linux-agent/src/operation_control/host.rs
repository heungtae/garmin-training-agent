use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

const STATE: &str = "installation-state";
const INITIALIZED: &[u8] = b"INITIALIZED\n";
// Linux open(2) flags. Open the object before examining ownership or type.
const NO_FOLLOW: i32 = 0o400000;
const NONBLOCK: i32 = 0o4000;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HostError {
    UnsupportedOs,
    AdminRequired,
    RuntimeMustBeUnprivileged,
    UnsafePath,
    Busy,
    State,
    NotInitialized,
    Conflict,
}

pub fn check_os(os_release: &str) -> Result<(), HostError> {
    let value = |name: &str| {
        os_release.lines().find_map(|line| {
            let (key, value) = line.split_once('=')?;
            (key == name).then(|| value.trim_matches('"'))
        })
    };
    let version = value("VERSION_ID").and_then(|version| {
        let (major, minor) = version.split_once('.')?;
        Some((major.parse::<u32>().ok()?, minor.parse::<u32>().ok()?))
    });
    if value("ID") != Some("ubuntu") || version.is_none_or(|version| version < (24, 4)) {
        return Err(HostError::UnsupportedOs);
    }
    Ok(())
}

pub fn validate_host(os_release: &str, uid: u32) -> Result<(), HostError> {
    check_os(os_release)?;
    if uid != 0 {
        return Err(HostError::AdminRequired);
    }
    Ok(())
}

pub fn initialize(root: &Path, uid: u32) -> Result<(), HostError> {
    let lock = lock_directory(root, uid, 0o700)?;
    match read_state(root, uid) {
        Ok(()) => return lock.sync_all().map_err(|_| HostError::State),
        Err(HostError::NotInitialized) => {}
        Err(error) => return Err(error),
    }
    let temporary = root.join(".initializing");
    match fs::symlink_metadata(&temporary) {
        Ok(metadata) if metadata.is_file() && metadata.uid() == uid => {
            fs::remove_file(&temporary).map_err(|_| HostError::State)?;
        }
        Ok(_) => return Err(HostError::UnsafePath),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err(HostError::State),
    }
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(&temporary)
        .map_err(|_| HostError::State)?;
    file.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))
        .map_err(|_| HostError::State)?;
    file.write_all(INITIALIZED)
        .and_then(|()| file.sync_all())
        .map_err(|_| HostError::State)?;
    fs::rename(temporary, root.join(STATE)).map_err(|_| HostError::State)?;
    lock.sync_all().map_err(|_| HostError::State)
}

pub fn verify_initialized(root: &Path, uid: u32) -> Result<(), HostError> {
    verify_directory(root, uid, 0o700)?;
    read_state(root, uid)
}

pub(crate) fn lock_directory(root: &Path, uid: u32, mode: u32) -> Result<File, HostError> {
    let directory = verify_directory(root, uid, mode)?;
    directory.try_lock().map_err(|error| match error {
        TryLockError::WouldBlock => HostError::Busy,
        TryLockError::Error(_) => HostError::State,
    })?;
    Ok(directory)
}

pub(crate) fn verify_directory(root: &Path, uid: u32, mode: u32) -> Result<File, HostError> {
    let directory = OpenOptions::new()
        .read(true)
        .custom_flags(NO_FOLLOW | NONBLOCK)
        .open(root)
        .map_err(|_| HostError::UnsafePath)?;
    let metadata = directory.metadata().map_err(|_| HostError::State)?;
    if !metadata.is_dir() || metadata.uid() != uid || metadata.mode() & 0o777 != mode {
        return Err(HostError::UnsafePath);
    }
    Ok(directory)
}

fn read_state(root: &Path, uid: u32) -> Result<(), HostError> {
    let file = OpenOptions::new()
        .read(true)
        .custom_flags(NO_FOLLOW | NONBLOCK)
        .open(root.join(STATE))
        .map_err(|error| match error.kind() {
            io::ErrorKind::NotFound => HostError::NotInitialized,
            _ => HostError::UnsafePath,
        })?;
    let metadata = file.metadata().map_err(|_| HostError::State)?;
    if !metadata.is_file() || metadata.uid() != uid || metadata.mode() & 0o777 != 0o600 {
        return Err(HostError::UnsafePath);
    }
    let mut content = Vec::new();
    file.take(INITIALIZED.len() as u64 + 1)
        .read_to_end(&mut content)
        .map_err(|_| HostError::State)?;
    if content != INITIALIZED {
        return Err(HostError::Conflict);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    const UBUNTU: &str = "ID=ubuntu\nVERSION_ID=\"24.04\"\n";
    const STATE: &str = "installation-state";

    struct TestRoot(PathBuf);

    impl TestRoot {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target")
                .join(format!(
                    "state-test-{}-{}",
                    std::process::id(),
                    NEXT.fetch_add(1, Ordering::Relaxed),
                ));
            fs::create_dir(&root).unwrap();
            fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
            Self(root)
        }

        fn uid(&self) -> u32 {
            fs::metadata(&self.0).unwrap().uid()
        }
    }

    impl Drop for TestRoot {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn ubuntu_minimum_and_later_are_supported() {
        assert_eq!(validate_host(UBUNTU, 0), Ok(()));
        assert_eq!(validate_host("ID=ubuntu\nVERSION_ID=26.04", 0), Ok(()));
    }

    #[test]
    fn previous_or_derivative_os_is_unsupported() {
        for os in [
            "ID=ubuntu\nVERSION_ID=23.10",
            "ID=ubuntu\nVERSION_ID=24.01",
            "ID=debian\nID_LIKE=ubuntu\nVERSION_ID=26.04",
            "ID=ubuntu\nVERSION_ID=24.04-invalid",
        ] {
            assert_eq!(validate_host(os, 0), Err(HostError::UnsupportedOs));
        }
    }

    #[test]
    fn administrator_is_required_but_systemd_is_not_a_prerequisite() {
        assert_eq!(validate_host(UBUNTU, 1000), Err(HostError::AdminRequired));
        assert_eq!(validate_host(UBUNTU, 0), Ok(()));
    }

    #[test]
    fn initialize_is_repeatable_and_does_not_replace_preserved_data() {
        let root = TestRoot::new();
        fs::write(root.0.join("preserved"), "existing").unwrap();
        initialize(&root.0, root.uid()).unwrap();
        initialize(&root.0, root.uid()).unwrap();
        assert_eq!(
            fs::read_to_string(root.0.join(STATE)).unwrap(),
            "INITIALIZED\n"
        );
        assert_eq!(
            fs::read_to_string(root.0.join("preserved")).unwrap(),
            "existing"
        );
        assert_eq!(
            fs::metadata(root.0.join(STATE)).unwrap().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn initialize_rejects_symbolic_link_and_non_private_root() {
        let root = TestRoot::new();
        let target = TestRoot::new();
        symlink(&target.0, root.0.join("escaped")).unwrap();
        assert_eq!(
            initialize(&root.0.join("escaped"), root.uid()),
            Err(HostError::UnsafePath)
        );
        fs::set_permissions(&root.0, fs::Permissions::from_mode(0o755)).unwrap();
        assert_eq!(initialize(&root.0, root.uid()), Err(HostError::UnsafePath));
        assert!(!target.0.join(STATE).exists());
    }

    #[test]
    fn state_write_failure_preserves_existing_path() {
        let root = TestRoot::new();
        fs::create_dir(root.0.join(STATE)).unwrap();
        assert_eq!(initialize(&root.0, root.uid()), Err(HostError::UnsafePath));
        assert!(root.0.join(STATE).is_dir());
    }

    #[test]
    fn concurrent_initialization_leaves_state_to_the_lock_owner() {
        let root = TestRoot::new();
        let lock = lock_directory(&root.0, root.uid(), 0o700).unwrap();
        assert_eq!(initialize(&root.0, root.uid()), Err(HostError::Busy));
        assert!(!root.0.join(STATE).exists());
        drop(lock);
        assert_eq!(initialize(&root.0, root.uid()), Ok(()));
    }
}
