//! GUID generation and parsing.

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::error::{KotoneError, Result};
pub use crate::guid_f1::{f1, f1_digest20};

pub const DEFAULT_F2: &str = "00000000000000";
pub const OBSERVED_F2: &str = "97cccc9966e22c";
pub const SEGMENT_LENGTHS: [usize; 6] = [36, 14, 14, 14, 14, 14];
const Z14: &str = "00000000000000";

/// Validate an android_id and return it unchanged (case is significant).
pub fn normalize_android_id(android_id: &str) -> Result<&str> {
    if android_id.len() != 16 || !android_id.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(KotoneError::InvalidInput(format!(
            "android_id must be exactly 16 hex characters, got: {android_id:?}"
        )));
    }
    Ok(android_id)
}

/// Return segment F4 = sha1(android_id ASCII)[-14:] as 14 lowercase hex chars.
pub fn f4(android_id: &str) -> Result<String> {
    let aid = normalize_android_id(android_id)?;
    let full = hex::encode(Sha1::digest(aid.as_bytes()));
    Ok(full[full.len() - 14..].to_string())
}

fn check_segment14<'a>(value: &'a str, name: &str) -> Result<&'a str> {
    let ok = value.len() == 14
        && value
            .bytes()
            .all(|b| (0x21..=0x7E).contains(&b) && b != b'.');
    if !ok {
        return Err(KotoneError::InvalidInput(format!(
            "{name} must be exactly 14 printable ASCII characters other than '.', got: {value:?}"
        )));
    }
    Ok(value)
}

/// Build the full 111-character GUID for an android_id.
pub fn build_guid(android_id: &str, f2: Option<&str>, conf2: Option<&str>) -> Result<String> {
    let aid = normalize_android_id(android_id)?;
    let f2_str = match f2 {
        Some(v) if !v.is_empty() => v,
        _ => DEFAULT_F2,
    };
    let f3_str = match conf2 {
        Some(v) if !v.is_empty() => v,
        _ => Z14,
    };
    let f2_norm = check_segment14(f2_str, "f2")?;
    let f3_norm = check_segment14(f3_str, "conf2")?;
    let f1_hex = hex::encode(f1(aid)?);
    let f4_hex = f4(aid)?;
    Ok(format!("{f1_hex}.{f2_norm}.{f3_norm}.{f4_hex}.{Z14}.{Z14}"))
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ParsedGuid {
    #[serde(rename = "F1")]
    pub f1: String,
    #[serde(rename = "F2")]
    pub f2: String,
    #[serde(rename = "F3")]
    pub f3: String,
    #[serde(rename = "F4")]
    pub f4: String,
    #[serde(rename = "F5")]
    pub f5: String,
    #[serde(rename = "F6")]
    pub f6: String,
    pub lengths: [usize; 6],
}

/// Split a GUID into its six segments and record their lengths.
pub fn parse_guid(guid: &str) -> Result<ParsedGuid> {
    let parts: Vec<&str> = guid.split('.').collect();
    if parts.len() != 6 {
        return Err(KotoneError::InvalidInput(format!(
            "a GUID has 6 dot-separated segments, got {}",
            parts.len()
        )));
    }
    let lengths = [
        parts[0].len(),
        parts[1].len(),
        parts[2].len(),
        parts[3].len(),
        parts[4].len(),
        parts[5].len(),
    ];
    if lengths != SEGMENT_LENGTHS {
        return Err(KotoneError::InvalidInput(format!(
            "segment lengths must be {SEGMENT_LENGTHS:?}, got {lengths:?}"
        )));
    }
    Ok(ParsedGuid {
        f1: parts[0].to_string(),
        f2: parts[1].to_string(),
        f3: parts[2].to_string(),
        f4: parts[3].to_string(),
        f5: parts[4].to_string(),
        f6: parts[5].to_string(),
        lengths,
    })
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuidVerification {
    pub valid: bool,
    pub f1_match: bool,
    pub f4_match: bool,
    pub expected_f1: String,
    pub expected_f4: String,
    pub segments: ParsedGuid,
}

/// Check that a GUID's F1 and F4 match the given android_id.
pub fn verify_guid(guid: &str, android_id: &str) -> Result<GuidVerification> {
    let aid = normalize_android_id(android_id)?;
    let parsed = parse_guid(guid)?;
    let expected_f1 = hex::encode(f1(aid)?);
    let expected_f4 = f4(aid)?;
    let f1_match = parsed.f1.to_ascii_lowercase() == expected_f1;
    let f4_match = parsed.f4.to_ascii_lowercase() == expected_f4;
    Ok(GuidVerification {
        valid: f1_match && f4_match,
        f1_match,
        f4_match,
        expected_f1,
        expected_f4,
        segments: parsed,
    })
}
