use garmin_training_agent::installation_identity::InstallationIdentity;
use garmin_training_agent::registration_inputs::{
    Decision, JobPurpose, RegistrationTarget, evaluate_registration_inputs,
};

#[test]
fn unavailable_operational_boundary_holds() {
    let target = RegistrationTarget {
        installation: InstallationIdentity::from_observation(1, 2, 3, 4),
        configuration_id: "synthetic-config".into(),
        revision: "synthetic-revision".into(),
        schedule_id: "synthetic-schedule".into(),
        purpose: JobPurpose::CollectionSync,
    };
    assert_eq!(evaluate_registration_inputs(&target), Decision::Hold);
}
