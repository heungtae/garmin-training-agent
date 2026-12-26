//! Read-only validation of the locally delivered C01 release and its pinned bytes.
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

const RELEASE_FILE: &str = "release.json";
const C01_SCHEMA_DIGEST: &str =
    "sha256:1740cc716f68d5a2b3fa881d549f5c18f5b4bbfefe796e7eca06de5be0fb490d";
const CONTRACTS: [&str; 6] = ["C03", "C04", "C05", "C06", "C07", "C08"];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ContractConsumerError {
    MissingArtifact,
    UnsafePath,
    InvalidManifest,
    DigestMismatch,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReleaseManifest {
    schema_version: String,
    release_id: String,
    created_at: String,
    common_digest: String,
    contracts: Vec<ReleaseContract>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ReleaseContract {
    contract_id: String,
    schema_id: String,
    schema_digest: String,
    fixtures_digest: String,
}

/// Validate C01 1.0.0 and every fixed local artifact referenced by its release.
/// This function never fetches or writes contract data.
pub fn verify_c01_registry(root: &Path) -> Result<(), ContractConsumerError> {
    let canonical_root = canonical_directory(root)?;
    let manifest_bytes = read_artifact(&canonical_root, RELEASE_FILE)?;
    let manifest: ReleaseManifest = serde_json::from_slice(&manifest_bytes)
        .map_err(|_| ContractConsumerError::InvalidManifest)?;
    validate_manifest(&manifest)?;

    let c01 = read_artifact(&canonical_root, "C01.schema.json")?;
    if digest(&c01) != C01_SCHEMA_DIGEST {
        return Err(ContractConsumerError::DigestMismatch);
    }
    let c01_schema: serde_json::Value =
        serde_json::from_slice(&c01).map_err(|_| ContractConsumerError::InvalidManifest)?;
    if c01_schema["$id"] != "urn:gta:contract:C01:1.0.0"
        || c01_schema["properties"]["schemaVersion"]["const"] != "1.0.0"
        || c01_schema["additionalProperties"] != false
    {
        return Err(ContractConsumerError::InvalidManifest);
    }

    let common = read_artifact(&canonical_root, "common.schema.json")?;
    if digest(&common) != manifest.common_digest {
        return Err(ContractConsumerError::DigestMismatch);
    }
    let fixtures = read_artifact(&canonical_root, "contract-cases.json")?;
    for contract in &manifest.contracts {
        let schema = read_artifact(
            &canonical_root,
            &format!("{}.schema.json", contract.contract_id),
        )?;
        if digest(&schema) != contract.schema_digest
            || digest(&fixtures) != contract.fixtures_digest
        {
            return Err(ContractConsumerError::DigestMismatch);
        }
    }
    Ok(())
}

fn validate_manifest(manifest: &ReleaseManifest) -> Result<(), ContractConsumerError> {
    if manifest.schema_version != "1.0.0"
        || manifest.release_id.is_empty()
        || !manifest
            .release_id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        || !is_utc_timestamp(&manifest.created_at)
        || !is_sha256(&manifest.common_digest)
    {
        return Err(ContractConsumerError::InvalidManifest);
    }
    let mut ids = BTreeSet::new();
    for contract in &manifest.contracts {
        if !CONTRACTS.contains(&contract.contract_id.as_str())
            || contract.schema_id != format!("urn:gta:contract:{}:1.0.0", contract.contract_id)
            || !ids.insert(contract.contract_id.as_str())
            || !is_sha256(&contract.schema_digest)
            || !is_sha256(&contract.fixtures_digest)
        {
            return Err(ContractConsumerError::InvalidManifest);
        }
    }
    if ids.len() != CONTRACTS.len() {
        return Err(ContractConsumerError::InvalidManifest);
    }
    Ok(())
}

fn canonical_directory(path: &Path) -> Result<PathBuf, ContractConsumerError> {
    let metadata =
        fs::symlink_metadata(path).map_err(|_| ContractConsumerError::MissingArtifact)?;
    if !metadata.is_dir() || metadata.file_type().is_symlink() {
        return Err(ContractConsumerError::UnsafePath);
    }
    fs::canonicalize(path).map_err(|_| ContractConsumerError::UnsafePath)
}

fn read_artifact(root: &Path, name: &str) -> Result<Vec<u8>, ContractConsumerError> {
    let path = root.join(name);
    let metadata = fs::symlink_metadata(&path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::NotFound {
            ContractConsumerError::MissingArtifact
        } else {
            ContractConsumerError::UnsafePath
        }
    })?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        return Err(ContractConsumerError::UnsafePath);
    }
    let canonical = fs::canonicalize(&path).map_err(|_| ContractConsumerError::UnsafePath)?;
    if !canonical.starts_with(root) {
        return Err(ContractConsumerError::UnsafePath);
    }
    fs::read(canonical).map_err(|_| ContractConsumerError::MissingArtifact)
}

fn digest(bytes: &[u8]) -> String {
    format!("sha256:{:x}", Sha256::digest(bytes))
}

fn is_sha256(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn is_utc_timestamp(value: &str) -> bool {
    let Some(core) = value.strip_suffix('Z') else {
        return false;
    };
    let timestamp = if let Some((base, fraction)) = core.split_once('.') {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
        base
    } else {
        core
    };
    let bytes = timestamp.as_bytes();
    if bytes.len() != 19
        || bytes.get(4) != Some(&b'-')
        || bytes.get(7) != Some(&b'-')
        || bytes.get(10) != Some(&b'T')
        || bytes.get(13) != Some(&b':')
        || bytes.get(16) != Some(&b':')
        || ![0..4, 5..7, 8..10, 11..13, 14..16, 17..19]
            .into_iter()
            .all(|range| bytes[range].iter().all(u8::is_ascii_digit))
    {
        return false;
    }
    let number = |range: std::ops::Range<usize>| {
        std::str::from_utf8(&bytes[range]).ok()?.parse::<u32>().ok()
    };
    let (Some(year), Some(month), Some(day), Some(hour), Some(minute), Some(second)) = (
        number(0..4),
        number(5..7),
        number(8..10),
        number(11..13),
        number(14..16),
        number(17..19),
    ) else {
        return false;
    };
    if !(1..=12).contains(&month) || hour > 23 || minute > 59 || second > 59 {
        return false;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (1..=days).contains(&day)
}
