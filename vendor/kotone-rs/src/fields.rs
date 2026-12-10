//! Closed-form builders for ExtDeviceAuthBlock body, OfflineSync, and padding layout.

use std::collections::{BTreeMap, HashMap};

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};

use crate::container::{aes128_cbc_decrypt_nopad, aes128_cbc_encrypt_nopad, select_leaf_cert};
use crate::error::{KotoneError, Result};
use crate::tllv::{
    os_rand_bytes, GapSpec, PaddingBlockSpec, RngLike, StreamLayout, ALL_SEMANTIC_TAGS,
    CONST_OFFLINE_SYNC_VERSION,
};

pub const K_EXT: [u8; 16] = [
    0xf7, 0x15, 0xc8, 0xfe, 0xbb, 0x21, 0x24, 0x3c, 0x64, 0xc4, 0x56, 0x13, 0xcf, 0x92, 0x42, 0xd5,
];
pub const IV_EXT: [u8; 16] = [
    0x3a, 0x27, 0xb2, 0x0f, 0xcb, 0x62, 0x67, 0x5a, 0xf4, 0x9a, 0x43, 0xa8, 0x79, 0x17, 0x8f, 0x67,
];
pub const RK10_EXT: [u8; 16] = [
    0xd9, 0x26, 0x3c, 0x66, 0x8e, 0xa6, 0x05, 0xad, 0x5a, 0x28, 0xca, 0x07, 0x68, 0xa4, 0xcd, 0x41,
];

pub const EXT_AUTH_CONST8: [u8; 8] = [0x0a, 0x0e, 0x00, 0x00, 0x00, 0x00, 0x00, 0x06];
pub const EXT_AUTH_TAIL_LEN_BE: [u8; 4] = [0x00, 0x00, 0x00, 0x20];

fn rand_bytes(n: usize, rng: Option<&mut dyn RngLike>) -> Result<Vec<u8>> {
    match rng {
        Some(r) => Ok(r.rand_bytes(n)),
        None => os_rand_bytes(n),
    }
}

/// Build the 80-byte encrypted ExtDeviceAuthBlock[8:88] body.
pub fn build_ext_device_auth_body(
    cert_der: &[u8],
    nonce16: Option<&[u8]>,
    tail32: Option<&[u8]>,
    mut rng: Option<&mut dyn RngLike>,
) -> Result<Vec<u8>> {
    let leaf = select_leaf_cert(cert_der)?;
    let cert_hash: [u8; 20] = Sha1::digest(&leaf.der).into();

    let n16 = match nonce16 {
        Some(v) => v.to_vec(),
        None => match rng.as_mut() {
            Some(r) => r.rand_bytes(16),
            None => os_rand_bytes(16)?,
        },
    };
    let t32 = match tail32 {
        Some(v) => v.to_vec(),
        None => match rng {
            Some(r) => r.rand_bytes(32),
            None => os_rand_bytes(32)?,
        },
    };
    if n16.len() != 16 {
        return Err(KotoneError::InvalidInput(format!(
            "nonce16 must be 16 bytes, got {}",
            n16.len()
        )));
    }
    if t32.len() != 32 {
        return Err(KotoneError::InvalidInput(format!(
            "tail32 must be 32 bytes, got {}",
            t32.len()
        )));
    }

    let mut pt80 = Vec::with_capacity(80);
    pt80.extend_from_slice(&n16);
    pt80.extend_from_slice(&EXT_AUTH_CONST8);
    pt80.extend_from_slice(&cert_hash);
    pt80.extend_from_slice(&EXT_AUTH_TAIL_LEN_BE);
    pt80.extend_from_slice(&t32);
    aes128_cbc_encrypt_nopad(&K_EXT, &IV_EXT, &pt80)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DecryptedExtDeviceAuthBody {
    pub valid: bool,
    pub checks: BTreeMap<String, bool>,
    pub nonce16_hex: String,
    pub const8_hex: String,
    pub cert_hash_hex: String,
    pub tail_len: u32,
    pub tail32_hex: String,
}

/// Decrypt and validate an 80-byte ExtDeviceAuthBlock[8:88] body.
pub fn decrypt_ext_device_auth_body(
    body80: &[u8],
    expected_cert_der: Option<&[u8]>,
) -> Result<DecryptedExtDeviceAuthBody> {
    if body80.len() != 80 {
        return Err(KotoneError::InvalidInput(format!(
            "ExtDeviceAuthBlock body must be 80 bytes, got {}",
            body80.len()
        )));
    }
    let pt80 = aes128_cbc_decrypt_nopad(&K_EXT, &IV_EXT, body80)?;
    let nonce16 = &pt80[0..16];
    let const8 = &pt80[16..24];
    let cert_hash = &pt80[24..44];
    let tail_len = u32::from_be_bytes(pt80[44..48].try_into().unwrap());
    let tail32 = &pt80[48..80];

    let mut checks = BTreeMap::new();
    checks.insert("const8_ok".into(), const8 == EXT_AUTH_CONST8);
    checks.insert("tail_len_ok".into(), tail_len == 32);
    if let Some(der) = expected_cert_der {
        let leaf = select_leaf_cert(der)?;
        let expected_hash: [u8; 20] = Sha1::digest(&leaf.der).into();
        checks.insert("cert_hash_ok".into(), cert_hash == expected_hash);
    }

    let valid = checks.values().all(|&v| v);
    Ok(DecryptedExtDeviceAuthBody {
        valid,
        checks,
        nonce16_hex: hex::encode(nonce16),
        const8_hex: hex::encode(const8),
        cert_hash_hex: hex::encode(cert_hash),
        tail_len,
        tail32_hex: hex::encode(tail32),
    })
}

/// Build the 40-byte OfflineSync (0x77966de1dc1083ad) value under version=0.
pub fn build_offline_sync_value(
    rng: Option<&mut dyn RngLike>,
    body36: Option<&[u8]>,
) -> Result<Vec<u8>> {
    let b36 = match body36 {
        Some(v) => v.to_vec(),
        None => rand_bytes(36, rng)?,
    };
    if b36.len() != 36 {
        return Err(KotoneError::InvalidInput(format!(
            "OfflineSync[4:40] must be 36 bytes, got {}",
            b36.len()
        )));
    }
    let mut out = Vec::with_capacity(40);
    out.extend_from_slice(&CONST_OFFLINE_SYNC_VERSION);
    out.extend_from_slice(&b36);
    Ok(out)
}

/// Sample semantic TLLV tail padding length.
pub fn sample_semantic_pad_len(vlen: usize, rng: &mut dyn RngLike) -> usize {
    let extra_blocks = (rng.rand_bytes(1)[0] as usize) % 12;
    let base_pad = 16 - (vlen % 16);
    base_pad + 16 * extra_blocks
}

/// Sample `(total, vlen)` pairs for one inter-semantic gap.
pub fn sample_gap_decoys(rng: &mut dyn RngLike) -> Vec<(usize, usize)> {
    let budget_blocks = (rng.rand_bytes(1)[0] as usize) % 25;
    if budget_blocks < 2 {
        return Vec::new();
    }
    let rem = (rng.rand_bytes(1)[0] as usize) % 16;
    let mut rem_blocks = budget_blocks;
    let mut out = Vec::new();
    while rem_blocks >= 2 {
        let max_body = rem_blocks - 1;
        let total_blocks = if rem_blocks <= 3 {
            max_body
        } else {
            let r = rng.rand_bytes(1)[0] as usize;
            let mut k = 1 + (r % max_body);
            if rem_blocks - (1 + k) == 1 {
                k = max_body;
            }
            k
        };
        let vlen_blocks = (rng.rand_bytes(1)[0] as usize) % total_blocks;
        let total = total_blocks * 16;
        let vlen = vlen_blocks * 16 + rem;
        out.push((total, vlen));
        rem_blocks -= 1 + total_blocks;
    }
    out
}

/// Build a complete [`StreamLayout`] for all 19 semantic TLLVs + 20 gaps (gap[00] always empty).
pub fn sample_default_layout(key_uri_len: usize, rng: &mut dyn RngLike) -> StreamLayout {
    let sem_vlens: [usize; 19] = [
        20,          // 00 SecurityLevelReport
        16,          // 01 AntiReplaySeed
        key_uri_len, // 02 AssetID
        8,           // 03 TransactionID
        4,           // 04 ProtocolVersionUsed
        4,           // 05 ProtocolVersionsSupported
        16,          // 06 ExtClientVersion
        88,          // 07 ExtDeviceAuthBlock
        64,          // 08 ReturnRequest (3 fixed + 5 decoys)
        8,           // 09 StreamingIndicator
        8,           // 10 ExtBuildCapability
        16,          // 11 MediaPlaybackState
        8,           // 12 ExtSessionNonce
        40,          // 13 OfflineSync
        16,          // 14 ClientCapabilities
        16,          // 15 DeviceInfo
        16,          // 16 SessionKeyR1Integrity
        112,         // 17 SessionKeyR1
        21,          // 18 R2
    ];
    let mut semantic_totals = HashMap::with_capacity(19);
    let mut gaps_before = vec![GapSpec::Blocks(Vec::new())];
    let mut tail_gap = GapSpec::Blocks(Vec::new());
    let mut pads_before_rr = 0usize;

    for (sem_idx, (&tag, &vl)) in ALL_SEMANTIC_TAGS.iter().zip(sem_vlens.iter()).enumerate() {
        let pad_len = sample_semantic_pad_len(vl, rng);
        semantic_totals.insert(tag, vl + pad_len);
        let mut gap_pads = sample_gap_decoys(rng);
        if sem_idx == 7 {
            while pads_before_rr + gap_pads.len() < 5 {
                let extra = sample_gap_decoys(rng);
                if extra.is_empty() {
                    gap_pads.push((32, (rng.rand_bytes(1)[0] as usize) % 16));
                } else {
                    gap_pads.extend(extra);
                }
            }
        }
        let specs: Vec<PaddingBlockSpec> = gap_pads
            .into_iter()
            .map(|(tot, pvl)| PaddingBlockSpec {
                total: tot,
                vlen: pvl,
                tag: None,
            })
            .collect();
        if sem_idx < 8 {
            pads_before_rr += specs.len();
        }
        if sem_idx < 18 {
            gaps_before.push(GapSpec::Blocks(specs));
        } else {
            tail_gap = GapSpec::Blocks(specs);
        }
    }

    StreamLayout {
        semantic_totals,
        gaps_before,
        tail_gap,
        return_request_decoy_count: 5,
        include_segment2: true,
        truncate_to_bytes: None,
        raw_gap_fill_byte: None,
    }
}
