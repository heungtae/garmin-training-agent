use super::host::HostError;
use std::path::{Path, PathBuf};

#[cfg(all(feature = "test-support", not(debug_assertions)))]
compile_error!("test-support is restricted to non-release builds");

/// Runtime path selection. Fixture roots are accepted only by builds that opt into
/// the non-default `test-support` feature.
#[derive(Clone, Debug)]
pub struct RuntimePaths {
    install_root: PathBuf,
    data_root: PathBuf,
    registry_root: PathBuf,
    os_release: PathBuf,
    fixture: bool,
}

impl RuntimePaths {
    pub fn discover() -> Result<Self, HostError> {
        #[cfg(feature = "test-support")]
        if let Some(root) = std::env::var_os("GTA_TEST_ROOT") {
            return Self::fixture(PathBuf::from(root));
        }
        Ok(Self {
            install_root: PathBuf::from("/usr/local/lib/garmin-training-agent"),
            data_root: PathBuf::from("/var/lib/garmin-training-agent"),
            registry_root: PathBuf::from("/usr/local/share/garmin-training-agent/contracts"),
            os_release: PathBuf::from("/etc/os-release"),
            fixture: false,
        })
    }

    #[cfg(feature = "test-support")]
    fn fixture(root: PathBuf) -> Result<Self, HostError> {
        use std::os::unix::fs::MetadataExt;
        let metadata = std::fs::symlink_metadata(&root).map_err(|_| HostError::UnsafePath)?;
        if !metadata.is_dir()
            || metadata.file_type().is_symlink()
            || metadata.uid() != unsafe { libc::geteuid() }
            || metadata.mode() & 0o777 != 0o700
        {
            return Err(HostError::UnsafePath);
        }
        let canonical = root.canonicalize().map_err(|_| HostError::UnsafePath)?;
        if canonical != root {
            return Err(HostError::UnsafePath);
        }
        Ok(Self {
            install_root: canonical.join("install"),
            data_root: canonical.join("data"),
            registry_root: canonical.join("registry"),
            os_release: canonical.join("os-release"),
            fixture: true,
        })
    }

    pub fn install_root(&self) -> &Path {
        &self.install_root
    }
    pub fn binary(&self) -> PathBuf {
        self.install_root.join("garmin-training-agent")
    }
    pub fn data_root(&self) -> &Path {
        &self.data_root
    }
    pub fn registry_root(&self) -> &Path {
        &self.registry_root
    }
    pub fn os_release(&self) -> &Path {
        &self.os_release
    }
    pub fn is_fixture(&self) -> bool {
        self.fixture
    }
    pub fn owner_uid(&self) -> u32 {
        if self.fixture {
            unsafe { libc::geteuid() }
        } else {
            0
        }
    }

    /// A one-shot barrier used only by the non-default test-support build to
    /// make real CLI process interleavings reproducible.
    pub fn wait_test_barrier(&self, stage: &str) {
        #[cfg(not(feature = "test-support"))]
        let _ = stage;
        #[cfg(feature = "test-support")]
        if self.fixture && std::env::var("GTA_TEST_BARRIER_STAGE").as_deref() == Ok(stage) {
            use std::{fs::OpenOptions, io::Write, thread, time::Duration};
            let root = self.install_root.parent().expect("fixture root");
            let barriers = root.join("barriers");
            match std::fs::symlink_metadata(&barriers) {
                Ok(metadata) if metadata.is_dir() && !metadata.file_type().is_symlink() => {}
                Ok(_) => return,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                    if std::fs::create_dir(&barriers).is_err() {
                        return;
                    }
                }
                Err(_) => return,
            }
            let Ok(canonical_barriers) = std::fs::canonicalize(&barriers) else {
                return;
            };
            if !canonical_barriers.starts_with(root) {
                return;
            }
            let entered = barriers.join(format!("{stage}.entered"));
            let mut marker = match OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&entered)
            {
                Ok(file) => file,
                Err(_) => return, // only the first lock owner waits
            };
            let _ = marker.write_all(b"entered");
            let _ = marker.sync_all();
            let release = barriers.join(format!("{stage}.release"));
            while !release.exists() {
                thread::sleep(Duration::from_millis(5));
            }
        }
    }
}
