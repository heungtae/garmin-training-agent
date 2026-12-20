//! 등록 입력을 같은 관측 시도에서 대조한다.
use crate::installation_identity::{
    IdentityComparison, InstallationIdentity, compare_installation_identity,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum JobPurpose {
    CollectionSync,
    PlanCheck,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegistrationTarget {
    pub installation: InstallationIdentity,
    pub configuration_id: String,
    pub revision: String,
    pub schedule_id: String,
    pub purpose: JobPurpose,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Decision {
    Match,
    Hold,
}

#[derive(Clone, Copy, Eq, PartialEq)]
enum Authority {
    ProtectedStore,
    RevisionStore,
}

struct RevisionEvidence {
    authority: Authority,
    scope: u64,
    configuration_id: String,
    revision: String,
}

struct IntentEvidence {
    authority: Authority,
    scope: u64,
    binding: RegistrationTarget,
}

// Only implementations inside this module may attest to a source and scope.
trait Boundary {
    fn begin(&mut self) -> Option<u64>;
    fn installation(&mut self, scope: u64) -> Option<(u64, InstallationIdentity)>;
    fn revision(&mut self, scope: u64) -> Option<RevisionEvidence>;
    fn intent(&mut self, scope: u64) -> Option<IntentEvidence>;
    fn consistent(&mut self, scope: u64) -> bool;
}

fn evaluate<B: Boundary>(boundary: &mut B, target: &RegistrationTarget) -> Decision {
    let Some(scope) = boundary.begin() else {
        return Decision::Hold;
    };
    let installation = boundary.installation(scope);
    let revision = boundary.revision(scope);
    let intent = boundary.intent(scope);
    let consistent = boundary.consistent(scope);
    match (installation, revision, intent) {
        (Some((i_scope, installation)), Some(revision), Some(intent))
            if i_scope == scope
                && revision.scope == scope
                && intent.scope == scope
                && revision.authority == Authority::RevisionStore
                && intent.authority == Authority::ProtectedStore
                && compare_installation_identity(Some(target.installation), Some(installation))
                    == IdentityComparison::Match
                && revision.configuration_id == target.configuration_id
                && revision.revision == target.revision
                && intent.binding == *target
                && consistent =>
        {
            Decision::Match
        }
        _ => Decision::Hold,
    }
}

struct Unavailable;
impl Boundary for Unavailable {
    fn begin(&mut self) -> Option<u64> {
        None
    }
    fn installation(&mut self, _: u64) -> Option<(u64, InstallationIdentity)> {
        None
    }
    fn revision(&mut self, _: u64) -> Option<RevisionEvidence> {
        None
    }
    fn intent(&mut self, _: u64) -> Option<IntentEvidence> {
        None
    }
    fn consistent(&mut self, _: u64) -> bool {
        false
    }
}

/// 운영 관측 경계가 연결되지 않으면 판정을 보류한다.
pub fn evaluate_registration_inputs(target: &RegistrationTarget) -> Decision {
    evaluate(&mut Unavailable, target)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Clone)]
    struct Synthetic {
        target: RegistrationTarget,
        scope: u64,
        stale: Option<u8>,
        missing: Option<u8>,
        unreadable: Option<u8>,
        protected: Option<bool>,
        committed: bool,
        consistent: bool,
        available: bool,
        reads: usize,
        wrong_authority: Option<u8>,
        wrong_evidence: Option<u8>,
        generation_before: u64,
        generation_after: u64,
        change_during_read: Option<u8>,
        revision_override: Option<(String, String)>,
        intent_override: Option<RegistrationTarget>,
        installation_override: Option<InstallationIdentity>,
    }
    impl Boundary for Synthetic {
        fn begin(&mut self) -> Option<u64> {
            if !self.available {
                return None;
            }
            self.scope += 1;
            Some(self.scope)
        }
        fn installation(&mut self, scope: u64) -> Option<(u64, InstallationIdentity)> {
            self.reads += 1;
            if self.change_during_read == Some(0) {
                let original = self.target.installation;
                self.target.installation = InstallationIdentity::from_observation(99, 2, 3, 4);
                self.generation_after += 1;
                self.target.installation = original;
                self.generation_after += 1;
            }
            (self.missing != Some(0) && self.unreadable != Some(0)).then_some((
                if self.stale == Some(0) {
                    scope - 1
                } else {
                    scope
                },
                self.installation_override
                    .unwrap_or(self.target.installation),
            ))
        }
        fn revision(&mut self, scope: u64) -> Option<RevisionEvidence> {
            self.reads += 1;
            if self.change_during_read == Some(1) {
                let original = self.target.revision.clone();
                self.target.revision = "changed-revision".into();
                self.generation_after += 1;
                self.target.revision = original;
                self.generation_after += 1;
            }
            (self.missing != Some(1) && self.unreadable != Some(1) && self.committed).then(|| {
                RevisionEvidence {
                    scope: if self.stale == Some(1) {
                        scope - 1
                    } else {
                        scope
                    },
                    authority: if self.wrong_authority == Some(1) {
                        Authority::ProtectedStore
                    } else {
                        Authority::RevisionStore
                    },
                    configuration_id: if self.wrong_evidence == Some(1) {
                        "other".into()
                    } else if let Some((config, _)) = &self.revision_override {
                        config.clone()
                    } else {
                        self.target.configuration_id.clone()
                    },
                    revision: self.revision_override.as_ref().map_or_else(
                        || self.target.revision.clone(),
                        |(_, revision)| revision.clone(),
                    ),
                }
            })
        }
        fn intent(&mut self, scope: u64) -> Option<IntentEvidence> {
            self.reads += 1;
            if self.change_during_read == Some(2) {
                let original = self.target.schedule_id.clone();
                self.target.schedule_id = "changed-schedule".into();
                self.generation_after += 1;
                self.target.schedule_id = original;
                self.generation_after += 1;
            }
            (self.missing != Some(2) && self.unreadable != Some(2) && self.protected == Some(true))
                .then(|| {
                    let mut binding = self
                        .intent_override
                        .clone()
                        .unwrap_or_else(|| self.target.clone());
                    if self.wrong_evidence == Some(2) {
                        binding.schedule_id = "other".into();
                    }
                    IntentEvidence {
                        scope: if self.stale == Some(2) {
                            scope - 1
                        } else {
                            scope
                        },
                        authority: if self.wrong_authority == Some(2) {
                            Authority::RevisionStore
                        } else {
                            Authority::ProtectedStore
                        },
                        binding,
                    }
                })
        }
        fn consistent(&mut self, _: u64) -> bool {
            self.consistent && self.generation_before == self.generation_after
        }
    }
    fn sample() -> (RegistrationTarget, Synthetic) {
        let target = RegistrationTarget {
            installation: InstallationIdentity::from_observation(1, 2, 3, 4),
            configuration_id: "synthetic-config".into(),
            revision: "synthetic-rev".into(),
            schedule_id: "synthetic-schedule".into(),
            purpose: JobPurpose::CollectionSync,
        };
        let source = Synthetic {
            target: target.clone(),
            scope: 0,
            stale: None,
            missing: None,
            unreadable: None,
            protected: Some(true),
            committed: true,
            consistent: true,
            available: true,
            reads: 0,
            wrong_authority: None,
            wrong_evidence: None,
            generation_before: 1,
            generation_after: 1,
            change_during_read: None,
            revision_override: None,
            intent_override: None,
            installation_override: None,
        };
        (target, source)
    }
    #[test]
    fn both_purposes_match_and_retry_rereads() {
        let (mut target, mut source) = sample();
        assert_eq!(evaluate(&mut source, &target), Decision::Match);
        target.purpose = JobPurpose::PlanCheck;
        source.target = target.clone();
        assert_eq!(evaluate(&mut source, &target), Decision::Match);
        assert_eq!(source.reads, 6);
    }
    #[test]
    fn missing_and_stale_inputs_hold() {
        for index in 0..3 {
            let (target, mut source) = sample();
            source.missing = Some(index);
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
            assert_eq!(source.reads, 3);
            source.missing = None;
            source.stale = Some(index);
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        }
    }
    #[test]
    fn missing_authority_and_inconsistency_hold() {
        let (target, mut source) = sample();
        source.protected = Some(false);
        assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        source.protected = Some(true);
        source.committed = false;
        assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        source.committed = true;
        source.consistent = false;
        assert_eq!(evaluate(&mut source, &target), Decision::Hold);
    }
    #[test]
    fn unavailable_scope_never_reads() {
        let (target, mut source) = sample();
        source.available = false;
        assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        assert_eq!(source.reads, 0);
    }
    #[test]
    fn mismatched_binding_holds() {
        let (target, mut source) = sample();
        source.target.schedule_id = "other".into();
        assert_eq!(evaluate(&mut source, &target), Decision::Hold);
    }

    #[test]
    fn each_target_component_must_match() {
        for index in 0..5 {
            let (target, mut source) = sample();
            match index {
                0 => {
                    source.installation_override =
                        Some(InstallationIdentity::from_observation(9, 2, 3, 4))
                }
                1 => source.target.configuration_id = "other".into(),
                2 => source.target.revision = "other".into(),
                3 => source.target.schedule_id = "other".into(),
                _ => source.target.purpose = JobPurpose::PlanCheck,
            }
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        }
    }

    #[test]
    fn authority_and_evidence_must_belong_to_source_and_target() {
        for index in [1, 2] {
            let (target, mut source) = sample();
            source.wrong_authority = Some(index);
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
            source.wrong_authority = None;
            source.wrong_evidence = Some(index);
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        }
    }

    #[test]
    fn changed_and_restored_values_still_hold() {
        for changed_source in 0..3 {
            let (target, mut source) = sample();
            // The shared generation records the write even if the value is restored.
            source.change_during_read = Some(changed_source);
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
        }
    }

    #[test]
    fn independent_revision_and_intent_mismatches_hold() {
        for source_kind in 0..2 {
            for field in 0..2 {
                let (target, mut source) = sample();
                if source_kind == 0 {
                    let mut value = (target.configuration_id.clone(), target.revision.clone());
                    if field == 0 {
                        value.0 = "other".into();
                    } else {
                        value.1 = "other".into();
                    }
                    source.revision_override = Some(value);
                } else {
                    let mut intent = target.clone();
                    if field == 0 {
                        intent.configuration_id = "other".into();
                    } else {
                        intent.revision = "other".into();
                    }
                    source.intent_override = Some(intent);
                }
                assert_eq!(evaluate(&mut source, &target), Decision::Hold);
                assert_eq!(source.reads, 3);
            }
        }
    }

    #[test]
    fn retry_changed_or_missing_source_rereads_all() {
        for index in 0..3 {
            let (target, mut source) = sample();
            assert_eq!(evaluate(&mut source, &target), Decision::Match);
            source.missing = Some(index);
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
            assert_eq!(source.reads, 6);
        }
        for index in 0..3 {
            let (target, mut source) = sample();
            assert_eq!(evaluate(&mut source, &target), Decision::Match);
            match index {
                0 => {
                    source.target.installation = InstallationIdentity::from_observation(9, 2, 3, 4)
                }
                1 => {
                    source.revision_override =
                        Some((target.configuration_id.clone(), "changed".into()))
                }
                _ => {
                    let mut changed = target.clone();
                    changed.schedule_id = "changed".into();
                    source.intent_override = Some(changed);
                }
            }
            assert_eq!(evaluate(&mut source, &target), Decision::Hold);
            assert_eq!(source.reads, 6);
        }
    }

    #[test]
    fn original_input_cases_replay_each_observation_independently() {
        #[derive(Clone, Copy)]
        enum Change {
            MissingIntent,
            UnreadableIntent,
            IntentProtectionUnknown,
            IntentInstallationMismatch,
            IntentConfigurationMismatch,
            IntentRevisionMismatch,
            IntentScheduleMismatch,
            IntentPurposeMismatch,
            MissingRevision,
            UnreadableRevision,
            UncommittedRevision,
            RevisionConfigurationMismatch,
            RevisionValueMismatch,
            MissingInstallation,
            UnreadableInstallation,
            InstallationMismatch,
            StaleInstallation,
            StaleIntent,
            StaleRevision,
        }
        let cases = [
            (
                "V02",
                "missing intent",
                "observed.intent=null",
                Change::MissingIntent,
            ),
            (
                "V02",
                "intent unreadable",
                "observed.intent=unobservable",
                Change::UnreadableIntent,
            ),
            (
                "V02",
                "intent protection unknown",
                "observed.intent.protected=null",
                Change::IntentProtectionUnknown,
            ),
            (
                "V02",
                "wrong intent installation",
                "observed.intent.installation=fixture-other",
                Change::IntentInstallationMismatch,
            ),
            (
                "V02",
                "wrong intent configurationId",
                "observed.intent.configurationId=fixture-other",
                Change::IntentConfigurationMismatch,
            ),
            (
                "V02",
                "wrong intent configurationRevision",
                "observed.intent.configurationRevision=fixture-other",
                Change::IntentRevisionMismatch,
            ),
            (
                "V02",
                "wrong intent scheduleId",
                "observed.intent.scheduleId=fixture-other",
                Change::IntentScheduleMismatch,
            ),
            (
                "V02",
                "wrong intent jobPurpose",
                "observed.intent.jobPurpose=PLAN_CHECK",
                Change::IntentPurposeMismatch,
            ),
            (
                "V03",
                "missing revision",
                "observed.revision=null",
                Change::MissingRevision,
            ),
            (
                "V03",
                "revision unobservable",
                "observed.revision=unobservable",
                Change::UnreadableRevision,
            ),
            (
                "V03",
                "uncommitted revision",
                "observed.revision.committed=false",
                Change::UncommittedRevision,
            ),
            (
                "V03",
                "revision for another configuration",
                "observed.revision.configurationId=fixture-other",
                Change::RevisionConfigurationMismatch,
            ),
            (
                "V03",
                "different committed revision",
                "observed.revision.configurationRevision=fixture-other",
                Change::RevisionValueMismatch,
            ),
            (
                "V08",
                "missing installation",
                "observed.installation=null",
                Change::MissingInstallation,
            ),
            (
                "V08",
                "installation unobservable",
                "observed.installation=unobservable",
                Change::UnreadableInstallation,
            ),
            (
                "V08",
                "wrong installation",
                "observed.installation.id=fixture-other",
                Change::InstallationMismatch,
            ),
            (
                "V06",
                "retry uses stale installation",
                "stale installation scope",
                Change::StaleInstallation,
            ),
            (
                "V06",
                "retry uses stale intent",
                "stale intent scope",
                Change::StaleIntent,
            ),
            (
                "V06",
                "retry uses stale revision",
                "stale revision scope",
                Change::StaleRevision,
            ),
        ];

        for (requirement, name, changed_field, change) in cases {
            let (target, mut source) = sample();
            match change {
                Change::MissingIntent => source.missing = Some(2),
                Change::UnreadableIntent => source.unreadable = Some(2),
                Change::IntentProtectionUnknown => source.protected = None,
                Change::IntentInstallationMismatch
                | Change::IntentConfigurationMismatch
                | Change::IntentRevisionMismatch
                | Change::IntentScheduleMismatch
                | Change::IntentPurposeMismatch => {
                    let mut intent = target.clone();
                    match change {
                        Change::IntentInstallationMismatch => {
                            intent.installation =
                                InstallationIdentity::from_observation(9, 2, 3, 4);
                            // Crucial source independence: observed installation remains equal to target.
                            assert_eq!(source.target.installation, target.installation);
                        }
                        Change::IntentConfigurationMismatch => {
                            intent.configuration_id = "fixture-other".into()
                        }
                        Change::IntentRevisionMismatch => intent.revision = "fixture-other".into(),
                        Change::IntentScheduleMismatch => {
                            intent.schedule_id = "fixture-other".into()
                        }
                        Change::IntentPurposeMismatch => intent.purpose = JobPurpose::PlanCheck,
                        _ => unreachable!(),
                    }
                    source.intent_override = Some(intent);
                }
                Change::MissingRevision => source.missing = Some(1),
                Change::UnreadableRevision => source.unreadable = Some(1),
                Change::UncommittedRevision => source.committed = false,
                Change::RevisionConfigurationMismatch => {
                    source.revision_override =
                        Some(("fixture-other".into(), target.revision.clone()));
                }
                Change::RevisionValueMismatch => {
                    source.revision_override =
                        Some((target.configuration_id.clone(), "fixture-other".into()));
                }
                Change::MissingInstallation => source.missing = Some(0),
                Change::UnreadableInstallation => source.unreadable = Some(0),
                Change::InstallationMismatch => {
                    source.installation_override =
                        Some(InstallationIdentity::from_observation(9, 2, 3, 4));
                }
                Change::StaleInstallation => source.stale = Some(0),
                Change::StaleRevision => source.stale = Some(1),
                Change::StaleIntent => source.stale = Some(2),
            }
            assert_eq!(
                evaluate(&mut source, &target),
                Decision::Hold,
                "{requirement}: {name} ({changed_field})"
            );
        }
    }
}
