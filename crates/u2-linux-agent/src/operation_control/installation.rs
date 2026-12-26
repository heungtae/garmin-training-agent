use super::host::{HostError, lock_directory};
use super::paths::RuntimePaths;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt, fchown};
use std::path::Path;

const REMOVAL_INTENT: &str = ".removal-intent";
const NO_FOLLOW_NONBLOCK: i32 = 0o404000;

pub fn lock_management(paths: &RuntimePaths) -> Result<File, HostError> {
    create_install_directory(paths)?;
    lock_runtime(paths)
}

pub fn lock_runtime(paths: &RuntimePaths) -> Result<File, HostError> {
    lock_directory(paths.install_root(), paths.owner_uid(), 0o755)
}

pub fn lock_existing_management(paths: &RuntimePaths) -> Result<Option<File>, HostError> {
    match fs::symlink_metadata(paths.install_root()) {
        Ok(_) => lock_runtime(paths).map(Some),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(_) => Err(HostError::State),
    }
}

pub fn ensure_no_pending_removal(paths: &RuntimePaths) -> Result<(), HostError> {
    match fs::symlink_metadata(paths.install_root().join(REMOVAL_INTENT)) {
        Ok(_) => Err(HostError::Conflict),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(HostError::State),
    }
}

pub fn install(paths: &RuntimePaths, uid: u32, gid: u32) -> Result<(), HostError> {
    if uid == 0 || gid == 0 || (!paths.is_fixture() && !runtime_account_exists(uid, gid)?) {
        return Err(HostError::RuntimeMustBeUnprivileged);
    }
    let target = paths.binary();
    let directory = target.parent().expect("fixed installation directory");
    if pending_removal(paths)?.is_some() {
        return Err(HostError::Conflict);
    }
    create_install_directory(paths)?;
    let owner = paths.owner_uid();
    let root = super::host::verify_directory(directory, owner, 0o755)?;
    let mut source = File::open("/proc/self/exe").map_err(|_| HostError::State)?;
    if binary_exists(paths)? {
        if !same_binary(&mut source, &target)? {
            return Err(HostError::Conflict);
        }
        ensure_data_root(paths, uid, gid)?;
        return Ok(());
    }
    ensure_data_root(paths, uid, gid)?;
    let candidate = directory.join(".installing");
    delete_regular_root_file(&candidate, owner)?;
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o755)
        .open(&candidate)
        .map_err(|_| HostError::State)?;
    file.set_permissions(fs::Permissions::from_mode(0o755))
        .map_err(|_| HostError::State)?;
    io::copy(&mut source, &mut file).map_err(|_| HostError::State)?;
    file.sync_all().map_err(|_| HostError::State)?;
    fs::rename(candidate, target).map_err(|_| HostError::State)?;
    root.sync_all().map_err(|_| HostError::State)
}

pub fn binary_exists(paths: &RuntimePaths) -> Result<bool, HostError> {
    let target = paths.binary();
    let owner = paths.owner_uid();
    let directory = target.parent().expect("fixed installation directory");
    match fs::symlink_metadata(directory) {
        Ok(_) => {
            super::host::verify_directory(directory, owner, 0o755)?;
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(_) => return Err(HostError::State),
    }
    match fs::symlink_metadata(target) {
        Ok(metadata)
            if metadata.is_file()
                && metadata.uid() == owner
                && metadata.mode() & 0o777 == 0o755 =>
        {
            Ok(true)
        }
        Ok(_) => Err(HostError::UnsafePath),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err(HostError::State),
    }
}

pub fn verify_binary_identity(paths: &RuntimePaths) -> Result<(), HostError> {
    if binary_exists(paths)? {
        let installed = fs::metadata(paths.binary()).map_err(|_| HostError::State)?;
        let executing = fs::metadata("/proc/self/exe").map_err(|_| HostError::State)?;
        if (installed.dev(), installed.ino()) != (executing.dev(), executing.ino()) {
            return Err(HostError::Conflict);
        }
    }
    Ok(())
}

pub fn installation_identity(paths: &RuntimePaths) -> Result<Option<String>, HostError> {
    if !binary_exists(paths)? {
        return Ok(None);
    }
    let metadata = fs::symlink_metadata(paths.binary()).map_err(|_| HostError::State)?;
    Ok(Some(file_identity(&metadata)))
}

fn file_identity(metadata: &fs::Metadata) -> String {
    format!(
        "remove-{:x}-{:x}-{:x}-{:x}",
        metadata.dev(),
        metadata.ino(),
        metadata.ctime(),
        metadata.ctime_nsec()
    )
}

pub fn pending_removal(paths: &RuntimePaths) -> Result<Option<String>, HostError> {
    read_intent(paths.install_root(), paths.owner_uid())
}

fn read_intent(directory: &Path, uid: u32) -> Result<Option<String>, HostError> {
    let file = match OpenOptions::new()
        .read(true)
        .custom_flags(NO_FOLLOW_NONBLOCK)
        .open(directory.join(REMOVAL_INTENT))
    {
        Ok(file) => file,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(HostError::UnsafePath),
    };
    let metadata = file.metadata().map_err(|_| HostError::State)?;
    if !metadata.is_file() || metadata.uid() != uid || metadata.mode() & 0o777 != 0o600 {
        return Err(HostError::UnsafePath);
    }
    let mut content = String::new();
    file.take(129)
        .read_to_string(&mut content)
        .map_err(|_| HostError::State)?;
    let valid_identity = content.len() <= 128
        && content.strip_prefix("remove-").is_some_and(|fields| {
            let fields: Vec<_> = fields.split('-').collect();
            fields.len() == 4
                && fields.iter().all(|field| {
                    !field.is_empty() && field.bytes().all(|byte| byte.is_ascii_hexdigit())
                })
        });
    if !valid_identity {
        return Err(HostError::Conflict);
    }
    Ok(Some(content))
}

pub fn persist_removal(paths: &RuntimePaths, lock: &File, identity: &str) -> Result<(), HostError> {
    write_intent(paths.install_root(), lock, identity)
}

fn write_intent(directory: &Path, lock: &File, identity: &str) -> Result<(), HostError> {
    let pending = directory.join(REMOVAL_INTENT);
    let candidate = directory.join(".removal-intent-writing");
    let uid = lock.metadata().map_err(|_| HostError::State)?.uid();
    match fs::symlink_metadata(&candidate) {
        Ok(metadata) if metadata.is_file() && metadata.uid() == uid => {
            fs::remove_file(&candidate).map_err(|_| HostError::State)?;
        }
        Ok(_) => return Err(HostError::UnsafePath),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err(HostError::State),
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(&candidate)
        .map_err(|_| HostError::State)?;
    file.set_permissions(fs::Permissions::from_mode(0o600))
        .and_then(|()| file.write_all(identity.as_bytes()))
        .and_then(|()| file.sync_all())
        .map_err(|_| HostError::State)?;
    fs::rename(candidate, pending).map_err(|_| HostError::State)?;
    lock.sync_all().map_err(|_| HostError::State)
}

pub fn finish_removal(paths: &RuntimePaths, lock: &File) -> Result<(), HostError> {
    delete_regular_root_file(
        &paths.install_root().join(REMOVAL_INTENT),
        paths.owner_uid(),
    )?;
    lock.sync_all().map_err(|_| HostError::State)
}

pub fn remove_binary(paths: &RuntimePaths, expected: Option<&str>) -> Result<(), HostError> {
    verify_binary_identity(paths)?;
    if installation_identity(paths)?.as_deref() != expected {
        return Err(HostError::Conflict);
    }
    let target = paths.binary();
    delete_regular_root_file(&target, paths.owner_uid())?;
    let directory = target.parent().expect("fixed installation directory");
    match File::open(directory) {
        Ok(root) => root.sync_all().map_err(|_| HostError::State),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(HostError::State),
    }
}

fn ensure_data_root(paths: &RuntimePaths, uid: u32, gid: u32) -> Result<(), HostError> {
    let target = paths.data_root();
    match fs::symlink_metadata(target) {
        Ok(_) => return verify_data_root(target, uid, gid),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(_) => return Err(HostError::State),
    }
    let parent = if paths.is_fixture() {
        paths.install_root().parent().unwrap()
    } else {
        target.parent().expect("fixed data parent")
    };
    let candidate = parent.join(".garmin-training-agent.installing");
    create_directory(&candidate, 0o700, paths)?;
    let metadata = fs::symlink_metadata(&candidate).map_err(|_| HostError::State)?;
    if metadata.uid() == paths.owner_uid() && !paths.is_fixture() {
        let directory = super::host::verify_directory(&candidate, paths.owner_uid(), 0o700)?;
        fchown(&directory, Some(uid), Some(gid)).map_err(|_| HostError::State)?;
    }
    verify_data_root(&candidate, uid, gid)?;
    fs::rename(candidate, target).map_err(|_| HostError::State)?;
    File::open(parent)
        .and_then(|file| file.sync_all())
        .map_err(|_| HostError::State)
}

fn verify_data_root(path: &Path, uid: u32, gid: u32) -> Result<(), HostError> {
    let directory = super::host::verify_directory(path, uid, 0o700)?;
    if directory.metadata().map_err(|_| HostError::State)?.gid() != gid {
        return Err(HostError::UnsafePath);
    }
    Ok(())
}

fn runtime_account_exists(uid: u32, gid: u32) -> Result<bool, HostError> {
    let database = fs::read_to_string("/etc/passwd").map_err(|_| HostError::State)?;
    Ok(database.lines().any(|line| {
        let mut fields = line.split(':').skip(2);
        fields.next().and_then(|value| value.parse().ok()) == Some(uid)
            && fields.next().and_then(|value| value.parse().ok()) == Some(gid)
    }))
}

fn create_install_directory(paths: &RuntimePaths) -> Result<(), HostError> {
    create_directory(paths.install_root(), 0o755, paths)
}

fn create_directory(path: &Path, mode: u32, paths: &RuntimePaths) -> Result<(), HostError> {
    let owner = paths.owner_uid();
    let ancestors = if paths.is_fixture() {
        let root = paths.install_root().parent().ok_or(HostError::UnsafePath)?;
        if path.parent() != Some(root) {
            return Err(HostError::UnsafePath);
        }
        vec![root.to_path_buf()]
    } else {
        path.ancestors().skip(1).map(Path::to_path_buf).collect()
    };
    for ancestor in ancestors {
        let metadata = fs::symlink_metadata(&ancestor).map_err(|_| HostError::UnsafePath)?;
        if !metadata.is_dir() || metadata.uid() != owner || metadata.mode() & 0o022 != 0 {
            return Err(HostError::UnsafePath);
        }
    }
    match DirBuilder::new().mode(mode).create(path) {
        Ok(()) => {
            // A more restrictive caller umask can only remove owner permissions.
            fs::set_permissions(path, fs::Permissions::from_mode(mode))
                .map_err(|_| HostError::State)
        }
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(_) => Err(HostError::State),
    }
}

fn delete_regular_root_file(path: &Path, owner: u32) -> Result<(), HostError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_file() && metadata.uid() == owner => {
            fs::remove_file(path).map_err(|_| HostError::State)
        }
        Ok(_) => Err(HostError::UnsafePath),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(HostError::State),
    }
}

fn same_binary(source: &mut File, target: &Path) -> Result<bool, HostError> {
    let mut target = File::open(target).map_err(|_| HostError::State)?;
    let length = source.metadata().map_err(|_| HostError::State)?.len();
    if target.metadata().map_err(|_| HostError::State)?.len() != length {
        return Ok(false);
    }
    let mut remaining = length;
    let (mut left, mut right) = ([0; 8192], [0; 8192]);
    while remaining > 0 {
        let size = remaining.min(left.len() as u64) as usize;
        source
            .read_exact(&mut left[..size])
            .map_err(|_| HostError::State)?;
        target
            .read_exact(&mut right[..size])
            .map_err(|_| HostError::State)?;
        if left[..size] != right[..size] {
            return Ok(false);
        }
        remaining -= size as u64;
    }
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Fixture(PathBuf);

    impl Fixture {
        fn new() -> Self {
            static INDEX: AtomicUsize = AtomicUsize::new(0);
            let root = Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../target")
                .join(format!(
                    "install-test-{}-{}",
                    std::process::id(),
                    INDEX.fetch_add(1, Ordering::Relaxed),
                ));
            fs::create_dir(&root).unwrap();
            fs::set_permissions(&root, fs::Permissions::from_mode(0o755)).unwrap();
            Self(root)
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn persisted_intent_detects_replacement_of_same_content() {
        let root = Fixture::new();
        let binary = root.0.join("app");
        fs::write(&binary, "fixture").unwrap();
        let original = file_identity(&fs::metadata(&binary).unwrap());
        let uid = fs::metadata(&root.0).unwrap().uid();
        let lock = lock_directory(&root.0, uid, 0o755).unwrap();
        write_intent(&root.0, &lock, &original).unwrap();
        fs::rename(&binary, root.0.join("prior")).unwrap();
        fs::write(&binary, "fixture").unwrap();
        drop(lock);
        assert_eq!(read_intent(&root.0, uid).unwrap(), Some(original.clone()));
        assert_ne!(file_identity(&fs::metadata(&binary).unwrap()), original);
    }

    #[test]
    fn interruption_after_removal_keeps_durable_original_intent_and_data() {
        let root = Fixture::new();
        let uid = fs::metadata(&root.0).unwrap().uid();
        let lock = lock_directory(&root.0, uid, 0o755).unwrap();
        let binary = root.0.join("app");
        let preserved = root.0.join("preserved");
        fs::write(&binary, "fixture").unwrap();
        fs::write(&preserved, "data").unwrap();
        let identity = file_identity(&fs::metadata(&binary).unwrap());
        write_intent(&root.0, &lock, &identity).unwrap();
        fs::remove_file(&binary).unwrap();
        drop(lock);
        assert_eq!(read_intent(&root.0, uid).unwrap(), Some(identity));
        assert!(!binary.exists());
        assert_eq!(fs::read_to_string(preserved).unwrap(), "data");
    }

    #[test]
    fn installation_lock_blocks_a_separate_process() {
        if let Some(path) = std::env::var_os("GTA_TEST_LOCK_FIXTURE") {
            let root = PathBuf::from(path);
            let uid = fs::metadata(&root).unwrap().uid();
            assert!(matches!(
                lock_directory(&root, uid, 0o755),
                Err(HostError::Busy)
            ));
            return;
        }
        let root = Fixture::new();
        let uid = fs::metadata(&root.0).unwrap().uid();
        let lock = lock_directory(&root.0, uid, 0o755).unwrap();
        let result = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "operation_control::installation::tests::installation_lock_blocks_a_separate_process"])
            .env("GTA_TEST_LOCK_FIXTURE", &root.0)
            .output()
            .unwrap();
        assert!(result.status.success(), "{result:?}");
        drop(lock);
        assert!(lock_directory(&root.0, uid, 0o755).is_ok());
    }
}
