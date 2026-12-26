use garmin_training_agent::contract_consumer::{ContractConsumerError, verify_c01_registry};
use std::{
    fs,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

const RELEASE: &str = include_str!("fixtures/c01-release-v1.json");

struct Registry(PathBuf);

impl Registry {
    fn valid() -> Self {
        let root = std::env::temp_dir().join(format!(
            "gta-c01-runtime-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
        ));
        fs::create_dir_all(&root).unwrap();
        let workspace = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        for name in [
            "common.schema.json",
            "C01.schema.json",
            "C03.schema.json",
            "C04.schema.json",
            "C05.schema.json",
            "C06.schema.json",
            "C07.schema.json",
            "C08.schema.json",
        ] {
            fs::copy(workspace.join("spec/u1").join(name), root.join(name)).unwrap();
        }
        fs::copy(
            workspace.join("tests/u1/contract-cases.json"),
            root.join("contract-cases.json"),
        )
        .unwrap();
        fs::write(root.join("release.json"), RELEASE).unwrap();
        Self(root)
    }

    fn write_release(&self, release: &str) {
        fs::write(self.0.join("release.json"), release).unwrap();
    }
}

impl Drop for Registry {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn runtime_consumer_accepts_the_pinned_c01_release_and_exact_local_bytes() {
    let registry = Registry::valid();
    assert_eq!(verify_c01_registry(&registry.0), Ok(()));
}

#[test]
fn runtime_consumer_rejects_unknown_manifest_fields_and_unsupported_versions() {
    let registry = Registry::valid();
    registry
        .write_release(&RELEASE.replace("\"releaseId\":", "\"unapproved\": true, \"releaseId\":"));
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::InvalidManifest)
    );
    registry.write_release(&RELEASE.replace(
        "\"schemaVersion\": \"1.0.0\"",
        "\"schemaVersion\": \"2.0.0\"",
    ));
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::InvalidManifest)
    );
}

#[test]
fn runtime_consumer_rejects_invalid_timestamp_or_contract_set() {
    let registry = Registry::valid();
    registry.write_release(&RELEASE.replace("2026-11-18T00:00:00Z", "2026-02-30T00:00:00Z"));
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::InvalidManifest)
    );
    let duplicate = RELEASE.replace("\"contractId\": \"C04\"", "\"contractId\": \"C03\"");
    registry.write_release(&duplicate);
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::InvalidManifest)
    );
}

#[test]
fn runtime_consumer_rejects_changed_or_missing_contract_bytes() {
    let registry = Registry::valid();
    fs::write(registry.0.join("C03.schema.json"), "{}").unwrap();
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::DigestMismatch)
    );
    fs::remove_file(registry.0.join("C03.schema.json")).unwrap();
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::MissingArtifact)
    );
}

#[test]
fn runtime_consumer_rejects_a_symlinked_registry_artifact() {
    use std::os::unix::fs::symlink;
    let registry = Registry::valid();
    let external = registry.0.with_extension("external");
    fs::write(&external, RELEASE).unwrap();
    fs::remove_file(registry.0.join("release.json")).unwrap();
    symlink(&external, registry.0.join("release.json")).unwrap();
    assert_eq!(
        verify_c01_registry(&registry.0),
        Err(ContractConsumerError::UnsafePath)
    );
    let _ = fs::remove_file(external);
}
