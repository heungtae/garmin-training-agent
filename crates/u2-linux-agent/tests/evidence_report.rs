use serde_json::Value;

const EVIDENCE: &str = include_str!("../../../verification/u2-l01-evidence.json");

#[test]
fn evidence_report_distinguishes_synthetic_from_real_ubuntu_qualification() {
    let report: Value = serde_json::from_str(EVIDENCE).expect("evidence report JSON");
    assert_eq!(report["schemaVersion"], "1.0.0");
    assert_eq!(
        report["executionHost"]["classification"],
        "verification-only"
    );
    assert_eq!(report["evidence"]["syntheticControlled"]["status"], "PASS");
    assert_eq!(
        report["evidence"]["syntheticControlled"]["scope"],
        "automated synthetic tests"
    );
    assert_eq!(
        report["evidence"]["realSupportedUbuntu"]["status"],
        "NOT_QUALIFIED"
    );
    assert!(
        !report["evidence"]["realSupportedUbuntu"]["qualified"]
            .as_bool()
            .unwrap()
    );
    assert_eq!(report["evidence"]["notRun"].as_array().unwrap().len(), 6);
    assert!(report["executionHost"]["distribution"].is_string());
    assert!(report["executionHost"]["architecture"].is_string());
    assert!(report["executionHost"]["effectiveUid"].is_number());
    assert!(report["toolchain"]["rustc"].is_string());
    assert!(report["toolchain"]["cargo"].is_string());
    assert!(report["toolchain"]["python"].is_string());
    assert_eq!(report["results"]["format"], "PASS");
    assert_eq!(report["results"]["clippyWarningsDenied"], "PASS");
    assert_eq!(report["results"]["releaseBuild"], "PASS");
    assert_eq!(report["results"]["rustLibraryTests"], "22 passed");
    assert_eq!(report["results"]["c01Tests"], "7 passed");
    assert_eq!(report["results"]["cliTests"], "16 passed");
    assert_eq!(report["results"]["u1Tests"], "18 passed");
    assert_eq!(report["results"]["u1PreservedContracts"], "PASS");
    assert!(
        report["commands"]
            .as_array()
            .unwrap()
            .iter()
            .any(|command| {
                command
                    .as_str()
                    .is_some_and(|value| value.contains("verify-u2-l01.sh"))
            })
    );
    assert!(report["nextConfirmation"].is_string());
}
