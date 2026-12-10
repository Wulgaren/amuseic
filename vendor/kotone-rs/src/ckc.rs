//! Offline Content Key Context (CKC) container, TLV, and extended video-key parsing helpers.

use std::collections::{BTreeMap, HashMap};
use std::fmt;

use sha1::{Digest, Sha1};
use thiserror::Error;

use crate::container::{aes128_cbc_decrypt_nopad, aes128_ecb_encrypt};

pub const TAG_R1: u64 = 0xEA74_C464_5D5E_FEE9;
pub const TAG_ENCRYPTED_CK: u64 = 0x58B3_8165_AF0E_3D5A;
pub const TAG_EXTENDED_CK: u64 = 0x657F_8B8D_A628_EF83;
pub const TAG_SESSION_KEY_VERSION_USED: u64 = 0x42CA_089E_8E9F_A924;
pub const TAG_DURATION_CK: u64 = 0x47AC_F6A4_18CD_091A;
pub const TAG_HDCP: u64 = 0x2E52_F153_0D8D_DB4A;
pub const TAG_SECURITY_LEVEL_REQUIRED: u64 = 0x644C_B1DA_C031_3250;
pub const TAG_OFFLINE_KEY: u64 = 0x6375_D972_7060_218C;

pub const SESSION_KEY_GENERIC: u64 = 0x182B_0BB9_F373_83D1;
pub const SESSION_KEY_VIDEO: u64 = 0x02A6_9D25_F4B9_4C7C;

pub const HDCP_NOT_REQUIRED: u64 = 0xEF72_894C_A789_5B78;
pub const HDCP_TYPE_0: u64 = 0x4079_1AC7_8BD5_C571;
pub const HDCP_TYPE_1: u64 = 0x285A_0863_BBA8_E1D3;

pub const SECURITY_LEVEL_AUDIO: u64 = 0x17D9_9D57_4EED_567D;
pub const SECURITY_LEVEL_BASELINE: u64 = 0x32F0_0049_66A5_C4F8;
pub const SECURITY_LEVEL_MAIN: u64 = 0x4E7F_D924_21D5_88B4;

pub const EXTENDED_CK_PRIMARY_LEN: usize = 0x20;
pub const EXTENDED_CK_HEADER_LEN: usize = 32;

pub const HEADER_LEN: usize = 28;
pub const SLAB_HEADER_LEN: usize = 16;

pub const KNOWN_SLABS: [(&str, u64); 8] = [
    ("R1", TAG_R1),
    ("EncryptedCK", TAG_ENCRYPTED_CK),
    ("ExtendedCK", TAG_EXTENDED_CK),
    ("SessionKeyVersionUsed", TAG_SESSION_KEY_VERSION_USED),
    ("DurationCK", TAG_DURATION_CK),
    ("HDCPEnforcement", TAG_HDCP),
    ("SecurityLevelRequired", TAG_SECURITY_LEVEL_REQUIRED),
    ("OfflineKey", TAG_OFFLINE_KEY),
];

#[derive(Debug, Error)]
pub struct CkcError {
    pub message: String,
    pub detail: BTreeMap<String, String>,
}

impl CkcError {
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            detail: BTreeMap::new(),
        }
    }

    pub fn with_detail(mut self, key: impl Into<String>, val: impl fmt::Display) -> Self {
        self.detail.insert(key.into(), val.to_string());
        self
    }
}

impl fmt::Display for CkcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.detail.is_empty() {
            write!(f, "{}", self.message)
        } else {
            let suffix: Vec<String> = self
                .detail
                .iter()
                .map(|(k, v)| format!("{k}={v:?}"))
                .collect();
            write!(f, "{} ({})", self.message, suffix.join(", "))
        }
    }
}

pub type CkcResult<T> = std::result::Result<T, CkcError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CkcMessage {
    pub version: u32,
    pub reserved: u32,
    pub iv: [u8; 16],
    pub payload: Vec<u8>,
}

impl CkcMessage {
    pub fn payload_len(&self) -> usize {
        self.payload.len()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Slab {
    pub tag: u64,
    pub value: Vec<u8>,
    pub total: usize,
}

impl Slab {
    pub fn name(&self) -> String {
        for &(name, code) in &KNOWN_SLABS {
            if code == self.tag {
                return name.to_string();
            }
        }
        format!("0x{:x}", self.tag)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKeyVersionInfo {
    pub version: u32,
    pub reserved: u32,
    pub value: u64,
}

impl SessionKeyVersionInfo {
    pub fn kind(&self) -> String {
        match self.value {
            SESSION_KEY_GENERIC => "generic".to_string(),
            SESSION_KEY_VIDEO => "video".to_string(),
            other => format!("0x{other:x}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtendedCkPayload {
    pub primary_len: usize,
    pub extended_len: usize,
    pub content_iv: [u8; 16],
    pub wrapped_key: [u8; 16],
    pub header_version: u32,
    pub header_magic: u32,
    pub header_extra: Vec<u8>,
    pub extended_blob: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CkcMetadata {
    pub key_format_tag: Option<u64>,
    pub session_key_version: Option<SessionKeyVersionInfo>,
    pub hdcp_level: Option<String>,
    pub security_level_required: Option<String>,
    pub extended_ck: Option<ExtendedCkPayload>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CkcKey {
    pub key: Vec<u8>,
    pub iv: [u8; 16],
    pub r1: Vec<u8>,
    pub slabs: Vec<Slab>,
}

pub fn parse_session_key_version(value: &[u8]) -> CkcResult<SessionKeyVersionInfo> {
    if value.len() != 16 {
        return Err(
            CkcError::new("SessionKeyVersionUsed must be 16 bytes").with_detail("length", value.len())
        );
    }
    let version = u32::from_be_bytes(value[0..4].try_into().unwrap());
    let reserved = u32::from_be_bytes(value[4..8].try_into().unwrap());
    let sk_val = u64::from_be_bytes(value[8..16].try_into().unwrap());
    Ok(SessionKeyVersionInfo {
        version,
        reserved,
        value: sk_val,
    })
}

pub fn parse_extended_ck(value: &[u8]) -> CkcResult<ExtendedCkPayload> {
    if value.len() < 8 + EXTENDED_CK_PRIMARY_LEN + EXTENDED_CK_HEADER_LEN {
        return Err(CkcError::new("ExtendedCK block is truncated").with_detail("length", value.len()));
    }
    let primary_len = u32::from_be_bytes(value[0..4].try_into().unwrap()) as usize;
    let extended_len = u32::from_be_bytes(value[4..8].try_into().unwrap()) as usize;
    if primary_len != EXTENDED_CK_PRIMARY_LEN {
        return Err(
            CkcError::new("ExtendedCK primary block length must be 32 bytes")
                .with_detail("primary_len", primary_len),
        );
    }
    let expected_len = 8 + primary_len + EXTENDED_CK_HEADER_LEN + extended_len;
    if value.len() != expected_len {
        return Err(
            CkcError::new("ExtendedCK length does not match declared header sizes")
                .with_detail("declared", expected_len)
                .with_detail("actual", value.len())
                .with_detail("primary_len", primary_len)
                .with_detail("extended_len", extended_len),
        );
    }
    let content_iv: [u8; 16] = value[8..24].try_into().unwrap();
    let wrapped_key: [u8; 16] = value[24..40].try_into().unwrap();
    let header_version = u32::from_be_bytes(value[40..44].try_into().unwrap());
    let header_magic = u32::from_be_bytes(value[44..48].try_into().unwrap());
    let header_extra = value[48..72].to_vec();
    let extended_blob = value[72..72 + extended_len].to_vec();
    Ok(ExtendedCkPayload {
        primary_len,
        extended_len,
        content_iv,
        wrapped_key,
        header_version,
        header_magic,
        header_extra,
        extended_blob,
    })
}

pub fn inspect_ckc_slabs(slabs: &[Slab]) -> CkcResult<CkcMetadata> {
    let by_tag: HashMap<u64, &Slab> = slabs.iter().map(|s| (s.tag, s)).collect();
    let mut key_format_tag = None;
    let mut extended_ck = None;

    if by_tag.contains_key(&TAG_ENCRYPTED_CK) {
        key_format_tag = Some(TAG_ENCRYPTED_CK);
    } else if let Some(ext_slab) = by_tag.get(&TAG_EXTENDED_CK) {
        key_format_tag = Some(TAG_EXTENDED_CK);
        extended_ck = Some(parse_extended_ck(&ext_slab.value)?);
    }

    let sk_ver = match by_tag.get(&TAG_SESSION_KEY_VERSION_USED) {
        Some(s) => Some(parse_session_key_version(&s.value)?),
        None => None,
    };

    let hdcp_level = by_tag.get(&TAG_HDCP).and_then(|s| {
        if s.value.len() == 16 {
            let v = u64::from_be_bytes(s.value[0..8].try_into().unwrap());
            Some(match v {
                HDCP_NOT_REQUIRED => "none".to_string(),
                HDCP_TYPE_0 => "type-0".to_string(),
                HDCP_TYPE_1 => "type-1".to_string(),
                other => format!("0x{other:x}"),
            })
        } else {
            None
        }
    });

    let sec_req = by_tag.get(&TAG_SECURITY_LEVEL_REQUIRED).and_then(|s| {
        if s.value.len() == 16 {
            let v = u64::from_be_bytes(s.value[8..16].try_into().unwrap());
            Some(match v {
                SECURITY_LEVEL_AUDIO => "audio".to_string(),
                SECURITY_LEVEL_BASELINE => "baseline".to_string(),
                SECURITY_LEVEL_MAIN => "main".to_string(),
                other => format!("0x{other:x}"),
            })
        } else {
            None
        }
    });

    Ok(CkcMetadata {
        key_format_tag,
        session_key_version: sk_ver,
        hdcp_level,
        security_level_required: sec_req,
        extended_ck,
    })
}

pub fn parse_ckc(data: &[u8]) -> CkcResult<CkcMessage> {
    if data.len() < HEADER_LEN {
        return Err(CkcError::new("CKC is shorter than its header").with_detail("length", data.len()));
    }
    let version = u32::from_be_bytes(data[0..4].try_into().unwrap());
    let reserved = u32::from_be_bytes(data[4..8].try_into().unwrap());
    let iv: [u8; 16] = data[8..24].try_into().unwrap();
    let payload_len = u32::from_be_bytes(data[24..28].try_into().unwrap()) as usize;
    if payload_len % 16 != 0 {
        return Err(
            CkcError::new("CKC payload is not 16-byte aligned")
                .with_detail("payload_len", payload_len),
        );
    }
    let expected = HEADER_LEN + payload_len;
    if data.len() != expected {
        return Err(CkcError::new("CKC length does not match its declared payload")
            .with_detail("declared", expected)
            .with_detail("actual", data.len()));
    }
    Ok(CkcMessage {
        version,
        reserved,
        iv,
        payload: data[HEADER_LEN..].to_vec(),
    })
}

pub fn parse_slabs(buffer: &[u8]) -> CkcResult<Vec<Slab>> {
    let mut slabs = Vec::new();
    let mut offset = 0usize;
    let total_buffer = buffer.len();
    while offset < total_buffer {
        if total_buffer - offset < SLAB_HEADER_LEN {
            return Err(CkcError::new("truncated TLV header").with_detail("offset", offset));
        }
        let tag = u64::from_be_bytes(buffer[offset..offset + 8].try_into().unwrap());
        let total = u32::from_be_bytes(buffer[offset + 8..offset + 12].try_into().unwrap()) as usize;
        let vlen = u32::from_be_bytes(buffer[offset + 12..offset + 16].try_into().unwrap()) as usize;
        if total % 16 != 0 {
            return Err(CkcError::new("TLV total is not 16-byte aligned")
                .with_detail("tag", format!("0x{tag:x}"))
                .with_detail("total", total));
        }
        if vlen > total {
            return Err(CkcError::new("TLV value is longer than its block")
                .with_detail("tag", format!("0x{tag:x}"))
                .with_detail("vlen", vlen)
                .with_detail("total", total));
        }
        let end = offset + SLAB_HEADER_LEN + total;
        if end > total_buffer {
            return Err(CkcError::new("TLV overruns the buffer")
                .with_detail("tag", format!("0x{tag:x}"))
                .with_detail("offset", offset));
        }
        slabs.push(Slab {
            tag,
            value: buffer[offset + SLAB_HEADER_LEN..offset + SLAB_HEADER_LEN + vlen].to_vec(),
            total,
        });
        offset = end;
    }
    Ok(slabs)
}

pub fn ckc_wrap_key(r1: &[u8], anti_replay_seed: &[u8]) -> CkcResult<[u8; 16]> {
    if anti_replay_seed.len() != 16 {
        return Err(
            CkcError::new("anti-replay seed must be 16 bytes")
                .with_detail("length", anti_replay_seed.len()),
        );
    }
    if r1.is_empty() {
        return Err(CkcError::new("R1 is empty"));
    }
    let sha1 = Sha1::digest(r1);
    let key = aes128_ecb_encrypt(&sha1[..16], anti_replay_seed)
        .map_err(|e| CkcError::new(e.to_string()))?;
    Ok(key.try_into().unwrap())
}

pub fn decrypt_ckc_slabs(
    ckc: &CkcMessage,
    r1: &[u8],
    anti_replay_seed: &[u8],
) -> CkcResult<Vec<Slab>> {
    let wrap_key = ckc_wrap_key(r1, anti_replay_seed)?;
    let plaintext = aes128_cbc_decrypt_nopad(&wrap_key, &ckc.iv, &ckc.payload)
        .map_err(|e| CkcError::new(e.to_string()))?;
    let slabs = parse_slabs(&plaintext)?;
    if let Some(r1_slab) = slabs.iter().find(|s| s.tag == TAG_R1) {
        if r1_slab.value.as_slice() != r1 {
            return Err(CkcError::new("CKC R1 does not echo the SPC R1"));
        }
    }
    Ok(slabs)
}

pub fn unwrap_ckc_extended(
    ckc: &CkcMessage,
    r1: &[u8],
    anti_replay_seed: &[u8],
) -> CkcResult<(ExtendedCkPayload, CkcMetadata, Vec<Slab>)> {
    let slabs = decrypt_ckc_slabs(ckc, r1, anti_replay_seed)?;
    let meta = inspect_ckc_slabs(&slabs)?;
    let ext = meta.extended_ck.clone().ok_or_else(|| {
        let tags: Vec<String> = slabs.iter().map(|s| format!("0x{:x}", s.tag)).collect();
        CkcError::new("CKC has no ExtendedCK (0x657f8b8da628ef83) block")
            .with_detail("tags", tags.join(","))
    })?;
    Ok((ext, meta, slabs))
}

pub fn unwrap_ckc(
    ckc: &CkcMessage,
    r1: &[u8],
    anti_replay_seed: &[u8],
    sk: &[u8],
) -> CkcResult<CkcKey> {
    if sk.len() != 16 {
        return Err(CkcError::new("session key must be 16 bytes").with_detail("length", sk.len()));
    }
    let slabs = decrypt_ckc_slabs(ckc, r1, anti_replay_seed)?;
    let enc_slab = slabs.iter().find(|s| s.tag == TAG_ENCRYPTED_CK);
    if enc_slab.is_none() {
        if slabs.iter().any(|s| s.tag == TAG_EXTENDED_CK) {
            let meta = inspect_ckc_slabs(&slabs)?;
            let mut err = CkcError::new(
                "CKC uses extended video key format (0x657f8b8da628ef83) instead of v1 EncryptedCK",
            )
            .with_detail("key_format", format!("0x{TAG_EXTENDED_CK:x}"));
            if let Some(skv) = &meta.session_key_version {
                err = err.with_detail("session_key_version", skv.kind());
            }
            if let Some(hdcp) = &meta.hdcp_level {
                err = err.with_detail("hdcp_level", hdcp);
            }
            if let Some(sec) = &meta.security_level_required {
                err = err.with_detail("security_level_required", sec);
            }
            if let Some(ext) = &meta.extended_ck {
                err = err
                    .with_detail("primary_len", ext.primary_len)
                    .with_detail("extended_len", ext.extended_len)
                    .with_detail("header_magic", format!("0x{:x}", ext.header_magic))
                    .with_detail("content_iv_hex", hex::encode(ext.content_iv));
            }
            return Err(err);
        }
        let tags: Vec<String> = slabs.iter().map(|s| format!("0x{:x}", s.tag)).collect();
        return Err(
            CkcError::new("CKC has no EncryptedCK block").with_detail("tags", tags.join(","))
        );
    }

    let encrypted = &enc_slab.unwrap().value;
    if encrypted.len() != 32 {
        return Err(
            CkcError::new("EncryptedCK must hold a 16-byte IV and a 16-byte parcel")
                .with_detail("length", encrypted.len()),
        );
    }
    let content_iv: [u8; 16] = encrypted[0..16].try_into().unwrap();
    let content_key = crate::container::aes128_ecb_decrypt(sk, &encrypted[16..32])
        .map_err(|e| CkcError::new(e.to_string()))?;
    Ok(CkcKey {
        key: content_key,
        iv: content_iv,
        r1: r1.to_vec(),
        slabs,
    })
}
