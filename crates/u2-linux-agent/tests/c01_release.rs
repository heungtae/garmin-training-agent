use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const VALID_RELEASE: &str = include_str!("fixtures/c01-release-v1.json");
const C01_SCHEMA: &str = include_str!("../../../spec/u1/C01.schema.json");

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

fn parse_release(input: &str) -> Result<ReleaseManifest, String> {
    let release: ReleaseManifest =
        serde_json::from_str(input).map_err(|error| error.to_string())?;
    if release.schema_version != "1.0.0" {
        return Err("unsupported C01 schemaVersion".into());
    }
    if release.release_id.is_empty() || !is_timestamp(&release.created_at) {
        return Err("invalid release identity or timestamp".into());
    }
    if !is_sha256(&release.common_digest) {
        return Err("invalid commonDigest".into());
    }
    let mut contract_ids = BTreeSet::new();
    for contract in &release.contracts {
        let expected_schema = format!("urn:gta:contract:{}:1.0.0", contract.contract_id);
        if !matches!(
            contract.contract_id.as_str(),
            "C03" | "C04" | "C05" | "C06" | "C07" | "C08"
        ) || contract.schema_id != expected_schema
            || !contract_ids.insert(contract.contract_id.as_str())
            || !is_sha256(&contract.schema_digest)
            || !is_sha256(&contract.fixtures_digest)
        {
            return Err("invalid or duplicate C01 contract entry".into());
        }
    }
    if contract_ids != ["C03", "C04", "C05", "C06", "C07", "C08"].into() {
        return Err("C01 release must declare C03 through C08 exactly once".into());
    }
    Ok(release)
}

fn is_sha256(value: &str) -> bool {
    value.strip_prefix("sha256:").is_some_and(|hex| {
        hex.len() == 64
            && hex
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

fn is_timestamp(value: &str) -> bool {
    let Some(core) = value.strip_suffix('Z') else {
        return false;
    };
    let timestamp_core = if let Some((base, fraction)) = core.split_once('.') {
        if fraction.is_empty() || !fraction.bytes().all(|byte| byte.is_ascii_digit()) {
            return false;
        }
        base
    } else {
        core
    };
    let bytes = timestamp_core.as_bytes();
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
        std::str::from_utf8(&bytes[range])
            .ok()
            .and_then(|value| value.parse::<u32>().ok())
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

fn verify_c01_schema_digest(schema: &str, expected_hex: &str) -> Result<(), String> {
    let actual = format!("{:x}", Sha256::digest(schema.as_bytes()));
    if actual == expected_hex {
        Ok(())
    } else {
        Err(format!("C01 schema digest mismatch: {actual}"))
    }
}

fn verify_c01_schema_digest_from_path(path: &Path) -> Result<(), String> {
    let schema = fs::read_to_string(path).map_err(|error| error.to_string())?;
    verify_c01_schema_digest(
        &schema,
        "1740cc716f68d5a2b3fa881d549f5c18f5b4bbfefe796e7eca06de5be0fb490d",
    )
}

#[test]
fn c01_v1_release_fixture_is_strictly_parsed_and_pinned() {
    let release = parse_release(VALID_RELEASE).expect("approved C01 release fixture");
    assert_eq!(release.schema_version, "1.0.0");
    assert_eq!(release.contracts.len(), 6);
    let schema: Value = serde_json::from_str(C01_SCHEMA).expect("strict C01 schema JSON");
    assert_eq!(schema["$id"], "urn:gta:contract:C01:1.0.0");
    assert_eq!(schema["properties"]["schemaVersion"]["const"], "1.0.0");
    assert_eq!(schema["additionalProperties"], false);
    verify_c01_schema_digest(
        C01_SCHEMA,
        "1740cc716f68d5a2b3fa881d549f5c18f5b4bbfefe796e7eca06de5be0fb490d",
    )
    .expect("pinned C01 schema digest");
}

#[test]
fn c01_release_rejects_unknown_fields_and_wrong_version() {
    let unknown_field =
        VALID_RELEASE.replace("\"releaseId\":", "\"unapproved\": true, \"releaseId\":");
    assert!(parse_release(&unknown_field).is_err());

    let wrong_version = VALID_RELEASE.replace(
        "\"schemaVersion\": \"1.0.0\"",
        "\"schemaVersion\": \"2.0.0\"",
    );
    assert!(parse_release(&wrong_version).is_err());
}

#[test]
fn c01_release_rejects_non_utc_and_invalid_calendar_timestamps() {
    for timestamp in [
        "2026-13-25T00:00:00Z",
        "2026-02-30T00:00:00Z",
        "2026-12-25T24:00:00Z",
        "2026-12-25T00:00:00+09:00",
        "2026-12-25T00:00:00.Z",
        "2026-12-25T00:00:00.1xZ",
    ] {
        let invalid = VALID_RELEASE.replace("2026-11-18T00:00:00Z", timestamp);
        assert!(parse_release(&invalid).is_err(), "accepted {timestamp}");
    }
}

#[test]
fn c01_release_accepts_utc_fractional_seconds() {
    let valid = VALID_RELEASE.replace("2026-11-18T00:00:00Z", "2026-11-18T00:00:00.100Z");
    assert!(parse_release(&valid).is_ok());
}

#[test]
fn c01_release_digests_match_the_bytes_of_local_contract_and_fixture_files() {
    let manifest = parse_release(VALID_RELEASE).expect("strict release manifest");
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let digest = |path: &Path| {
        let bytes = fs::read(root.join(path)).expect("local pinned contract file");
        format!("sha256:{:x}", Sha256::digest(bytes))
    };
    assert_eq!(
        manifest.common_digest,
        digest(Path::new("spec/u1/common.schema.json"))
    );
    let fixture_digest = digest(Path::new("tests/u1/contract-cases.json"));
    for contract in manifest.contracts {
        let schema_path = PathBuf::from(format!("spec/u1/{}.schema.json", contract.contract_id));
        assert_eq!(
            contract.schema_digest,
            digest(&schema_path),
            "{} schema",
            contract.contract_id
        );
        assert_eq!(
            contract.fixtures_digest, fixture_digest,
            "{} fixtures",
            contract.contract_id
        );
    }
}

#[test]
fn c01_release_digest_rejects_changed_or_missing_schema_bytes() {
    let changed = C01_SCHEMA.replace("1.0.0", "1.0.1");
    assert!(
        verify_c01_schema_digest(
            &changed,
            "1740cc716f68d5a2b3fa881d549f5c18f5b4bbfefe796e7eca06de5be0fb490d"
        )
        .is_err()
    );
    assert!(
        verify_c01_schema_digest_from_path(Path::new("spec/u1/missing-C01.schema.json")).is_err()
    );
}

#[test]
fn c01_fixture_contract_digests_are_strict_sha256_values() {
    let release = parse_release(VALID_RELEASE).unwrap();
    assert!(is_sha256(&release.common_digest));
    for contract in release.contracts {
        assert!(is_sha256(&contract.schema_digest));
        assert!(is_sha256(&contract.fixtures_digest));
    }
}
