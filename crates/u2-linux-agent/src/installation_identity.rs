//! 설치 파일 관측값의 동일성 대조.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InstallationIdentity {
    device: u64,
    inode: u64,
    change_seconds: i64,
    change_nanoseconds: i64,
}

impl InstallationIdentity {
    pub const fn from_observation(
        device: u64,
        inode: u64,
        change_seconds: i64,
        change_nanoseconds: i64,
    ) -> Self {
        Self {
            device,
            inode,
            change_seconds,
            change_nanoseconds,
        }
    }

    /// #11에서 사용한 설치 파일 관측 표현을 반환한다.
    pub fn observation_token(self) -> String {
        format!(
            "remove-{:x}-{:x}-{:x}-{:x}",
            self.device, self.inode, self.change_seconds, self.change_nanoseconds
        )
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum IdentityComparison {
    Match,
    Mismatch,
    Unconfirmed,
}

pub fn compare_installation_identity(
    expected: Option<InstallationIdentity>,
    observed: Option<InstallationIdentity>,
) -> IdentityComparison {
    match (expected, observed) {
        (Some(expected), Some(observed)) if expected == observed => IdentityComparison::Match,
        (Some(_), Some(_)) => IdentityComparison::Mismatch,
        _ => IdentityComparison::Unconfirmed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OBSERVED: InstallationIdentity = InstallationIdentity::from_observation(16, 42, -1, 5);

    #[test]
    fn keeps_the_original_token_format() {
        assert_eq!(
            OBSERVED.observation_token(),
            "remove-10-2a-ffffffffffffffff-5"
        );
        assert_eq!(
            compare_installation_identity(Some(OBSERVED), Some(OBSERVED)),
            IdentityComparison::Match
        );
    }

    #[test]
    fn changing_any_observation_field_breaks_the_match() {
        for different in [
            InstallationIdentity::from_observation(17, 42, -1, 5),
            InstallationIdentity::from_observation(16, 43, -1, 5),
            InstallationIdentity::from_observation(16, 42, -2, 5),
            InstallationIdentity::from_observation(16, 42, -1, 6),
        ] {
            assert_eq!(
                compare_installation_identity(Some(OBSERVED), Some(different)),
                IdentityComparison::Mismatch
            );
        }
    }

    #[test]
    fn missing_observations_leave_the_comparison_unconfirmed() {
        for (expected, observed) in [(None, Some(OBSERVED)), (Some(OBSERVED), None), (None, None)] {
            assert_eq!(
                compare_installation_identity(expected, observed),
                IdentityComparison::Unconfirmed
            );
        }
    }
}
