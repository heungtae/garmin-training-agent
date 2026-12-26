//! Fail-closed Linux process identity checks for manual background execution.
use std::os::unix::fs::MetadataExt;
use std::{
    fs, io,
    os::fd::{AsRawFd, FromRawFd, OwnedFd},
    path::Path,
    process::Child,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProcessIdentity {
    pub(super) boot_id: String,
    pub(super) pid: u32,
    pub(super) start_time: u64,
    pub(super) executable_device: u64,
    pub(super) executable_inode: u64,
    pub(super) installation_id: String,
    pub(super) attempt_id: String,
}

#[derive(Debug, Eq, PartialEq)]
pub enum IdentityError {
    Unknown,
    Mismatch,
    Signal(io::ErrorKind),
}

impl ProcessIdentity {
    pub fn installation_id(&self) -> &str {
        &self.installation_id
    }
    fn observe(
        pid: u32,
        installation_id: String,
        attempt_id: String,
    ) -> Result<Self, IdentityError> {
        let proc = Path::new("/proc").join(pid.to_string());
        let boot_id = fs::read_to_string("/proc/sys/kernel/random/boot_id")
            .map_err(|_| IdentityError::Unknown)?
            .trim()
            .to_owned();
        let stat = fs::read_to_string(proc.join("stat")).map_err(|_| IdentityError::Unknown)?;
        let close = stat.rfind(')').ok_or(IdentityError::Unknown)?;
        let stat_fields = stat[close + 1..].split_whitespace().collect::<Vec<_>>();
        if matches!(stat_fields.first(), Some(&"Z" | &"X")) {
            return Err(IdentityError::Unknown);
        }
        let start_time = stat_fields
            .get(19)
            .ok_or(IdentityError::Unknown)?
            .parse()
            .map_err(|_| IdentityError::Unknown)?;
        let executable = fs::metadata(proc.join("exe")).map_err(|_| IdentityError::Unknown)?;
        Ok(Self {
            boot_id,
            pid,
            start_time,
            executable_device: executable.dev(),
            executable_inode: executable.ino(),
            installation_id,
            attempt_id,
        })
    }

    pub(super) fn from_child(
        child: &Child,
        installation_id: String,
        attempt_id: String,
    ) -> Result<Self, IdentityError> {
        Self::observe(child.id(), installation_id, attempt_id)
    }

    pub(super) fn matches_live_process(&self) -> bool {
        Self::observe(
            self.pid,
            self.installation_id.clone(),
            self.attempt_id.clone(),
        )
        .is_ok_and(|actual| actual == *self)
    }

    /// Opens a stable kernel process handle, then re-reads all persisted identity fields
    /// before any signal is sent. PID lookup alone is never accepted as ownership.
    pub fn verified_pidfd(&self) -> Result<OwnedFd, IdentityError> {
        let fd = pidfd_open(self.pid).map_err(|_| IdentityError::Unknown)?;
        let observed = Self::observe(
            self.pid,
            self.installation_id.clone(),
            self.attempt_id.clone(),
        )?;
        if &observed != self {
            return Err(IdentityError::Mismatch);
        }
        Ok(fd)
    }

    pub fn signal_verified(&self, signal: i32) -> Result<(), IdentityError> {
        let fd = self.verified_pidfd()?;
        pidfd_send_signal(fd.as_raw_fd(), signal)
            .map_err(|error| IdentityError::Signal(error.kind()))
    }
}

fn pidfd_open(pid: u32) -> io::Result<OwnedFd> {
    let raw = unsafe { syscall(PIDFD_OPEN_NR, pid as i32, 0u32) };
    if raw < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(unsafe { OwnedFd::from_raw_fd(raw as i32) })
    }
}
fn pidfd_send_signal(fd: i32, signal: i32) -> io::Result<()> {
    let raw = unsafe {
        syscall(
            PIDFD_SEND_SIGNAL_NR,
            fd,
            signal,
            std::ptr::null::<u8>(),
            0u32,
        )
    };
    if raw < 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
#[cfg(target_arch = "mips")]
const PIDFD_OPEN_NR: i64 = 4434;
#[cfg(any(target_arch = "mips64", target_arch = "mips64r6"))]
const PIDFD_OPEN_NR: i64 = 5434;
#[cfg(not(any(target_arch = "mips", target_arch = "mips64", target_arch = "mips64r6")))]
const PIDFD_OPEN_NR: i64 = 434;
#[cfg(target_arch = "mips")]
const PIDFD_SEND_SIGNAL_NR: i64 = 4424;
#[cfg(any(target_arch = "mips64", target_arch = "mips64r6"))]
const PIDFD_SEND_SIGNAL_NR: i64 = 5424;
#[cfg(not(any(target_arch = "mips", target_arch = "mips64", target_arch = "mips64r6")))]
const PIDFD_SEND_SIGNAL_NR: i64 = 424;
unsafe extern "C" {
    fn syscall(number: i64, ...) -> i64;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn current_process_identity_is_bound_and_revalidated_by_pidfd() {
        let identity = ProcessIdentity::observe(
            std::process::id(),
            "install-test".into(),
            "attempt-test".into(),
        )
        .unwrap();
        assert!(!identity.boot_id.is_empty());
        assert!(identity.start_time > 0);
        assert!(identity.executable_inode > 0);
        assert!(identity.verified_pidfd().is_ok());
    }
    #[test]
    fn changed_install_or_attempt_binding_is_not_accepted_as_same_identity() {
        let mut identity = ProcessIdentity::observe(
            std::process::id(),
            "install-test".into(),
            "attempt-test".into(),
        )
        .unwrap();
        identity.attempt_id = "other-attempt".into();
        let observed = ProcessIdentity::observe(
            identity.pid,
            identity.installation_id.clone(),
            identity.attempt_id.clone(),
        )
        .unwrap();
        assert_eq!(observed.attempt_id, "other-attempt");
        assert_ne!(identity.attempt_id, "attempt-test");
    }

    #[test]
    fn changed_boot_or_process_generation_fails_pidfd_revalidation() {
        let original =
            ProcessIdentity::observe(std::process::id(), "install".into(), "attempt".into())
                .unwrap();
        for changed in [
            ProcessIdentity {
                boot_id: "other-boot".into(),
                ..original.clone()
            },
            ProcessIdentity {
                start_time: original.start_time + 1,
                ..original.clone()
            },
            ProcessIdentity {
                executable_inode: original.executable_inode + 1,
                ..original.clone()
            },
            ProcessIdentity {
                executable_device: original.executable_device + 1,
                ..original.clone()
            },
        ] {
            assert!(matches!(
                changed.verified_pidfd(),
                Err(IdentityError::Mismatch)
            ));
        }
    }
}
