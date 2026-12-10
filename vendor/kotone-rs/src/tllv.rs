//! SPC v2 plaintext TLLV stream — serializer and parser.

use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::error::{KotoneError, Result};
use crate::movieid::{mt_init_state, mt_temper, mt_twist, MT_N};

pub const TAG_SECURITY_LEVEL_REPORT: u64 = 0xB18E_E16E_A50F_6C02;
pub const TAG_ANTI_REPLAY_SEED: u64 = 0x89C9_0F12_2041_06B2;
pub const TAG_ASSET_ID: u64 = 0x1BF7_F53F_5D5D_5A1F;
pub const TAG_TRANSACTION_ID: u64 = 0x47AA_7AD3_4405_77DE;
pub const TAG_PROTOCOL_VERSION_USED: u64 = 0x5D81_BCBC_C7F6_1703;
pub const TAG_PROTOCOL_VERSIONS_SUPPORTED: u64 = 0x67B8_FB79_ECCE_1A13;
pub const TAG_EXT_CLIENT_VERSION: u64 = 0x90AC_153D_ACFF_0416;
pub const TAG_EXT_DEVICE_AUTH_BLOCK: u64 = 0x82C2_A59E_989C_D817;
pub const TAG_RETURN_REQUEST: u64 = 0x19F9_D4E5_AB76_09CB;
pub const TAG_STREAMING_INDICATOR: u64 = 0xABB0_256A_3184_3974;
pub const TAG_EXT_BUILD_CAPABILITY: u64 = 0xA8F4_7E43_AF7E_84E8;
pub const TAG_MEDIA_PLAYBACK_STATE: u64 = 0xEB8E_FDF2_B25A_B3A0;
pub const TAG_EXT_SESSION_NONCE: u64 = 0xC392_EC58_91EF_A7D0;
pub const TAG_OFFLINE_SYNC: u64 = 0x7796_6DE1_DC10_83AD;
pub const TAG_CLIENT_CAPABILITIES: u64 = 0x9C02_AF32_53C0_7FB2;
pub const TAG_DEVICE_INFO: u64 = 0xD43F_C6AB_C596_AAE7;
pub const TAG_SESSION_KEY_R1_INTEGRITY: u64 = 0xB349_D480_9E91_0687;
pub const TAG_SESSION_KEY_R1: u64 = 0x3D1A_10B8_BFFA_C2EC;
pub const TAG_R2: u64 = 0x71B5_595A_C152_1133;

// Extended / client-profile semantic tags:
pub const TAG_SUPPORTED_KEY_FORMATS: u64 = 0x8D8E_84FA_6CC3_5EB7;
pub const TAG_SUPPORTED_KEY_FORMAT_UNUSED: u64 = TAG_SUPPORTED_KEY_FORMATS;
pub const TAG_KEXT_DENY_LIST: u64 = 0x70EC_A657_3388_E329;
pub const TAG_DEVICE_IDENTITY: u64 = 0x94C1_7CD6_76C6_9B59;
pub const TAG_SKR1_V3: u64 = 0x697A_F621_3858_562F;
pub const TAG_R2_V3: u64 = 0xDB30_B89D_CB58_34B3;
pub const TAG_WINDOWS_EXT_CONTEXT: u64 = 0xC7C6_7FDB_AF10_FB7E;
pub const TAG_WINDOWS_EXT_FLAGS: u64 = 0xCDE1_413E_B749_A58C;
pub const TAG_MACOS_PLATFORM_EXT: u64 = 0x44D4_A37A_8E2A_749E;
pub const TAG_APPLE_SILICON_ATTESTATION: u64 = 0x43EF_AE04_6D54_49A5;
pub const TAG_APPLE_SILICON_CHIP_ID: u64 = 0x7564_40E2_4049_9F70;

pub const EXTENDED_TAGS: [u64; 10] = [
    TAG_SUPPORTED_KEY_FORMATS,
    TAG_KEXT_DENY_LIST,
    TAG_DEVICE_IDENTITY,
    TAG_SKR1_V3,
    TAG_R2_V3,
    TAG_WINDOWS_EXT_CONTEXT,
    TAG_WINDOWS_EXT_FLAGS,
    TAG_MACOS_PLATFORM_EXT,
    TAG_APPLE_SILICON_ATTESTATION,
    TAG_APPLE_SILICON_CHIP_ID,
];

pub const SEGMENT1_TAGS: [u64; 16] = [
    TAG_SECURITY_LEVEL_REPORT,
    TAG_ANTI_REPLAY_SEED,
    TAG_ASSET_ID,
    TAG_TRANSACTION_ID,
    TAG_PROTOCOL_VERSION_USED,
    TAG_PROTOCOL_VERSIONS_SUPPORTED,
    TAG_EXT_CLIENT_VERSION,
    TAG_EXT_DEVICE_AUTH_BLOCK,
    TAG_RETURN_REQUEST,
    TAG_STREAMING_INDICATOR,
    TAG_EXT_BUILD_CAPABILITY,
    TAG_MEDIA_PLAYBACK_STATE,
    TAG_EXT_SESSION_NONCE,
    TAG_OFFLINE_SYNC,
    TAG_CLIENT_CAPABILITIES,
    TAG_DEVICE_INFO,
];

pub const SEGMENT2_TAGS: [u64; 3] = [
    TAG_SESSION_KEY_R1_INTEGRITY,
    TAG_SESSION_KEY_R1,
    TAG_R2,
];

pub const ALL_SEMANTIC_TAGS: [u64; 19] = [
    TAG_SECURITY_LEVEL_REPORT,
    TAG_ANTI_REPLAY_SEED,
    TAG_ASSET_ID,
    TAG_TRANSACTION_ID,
    TAG_PROTOCOL_VERSION_USED,
    TAG_PROTOCOL_VERSIONS_SUPPORTED,
    TAG_EXT_CLIENT_VERSION,
    TAG_EXT_DEVICE_AUTH_BLOCK,
    TAG_RETURN_REQUEST,
    TAG_STREAMING_INDICATOR,
    TAG_EXT_BUILD_CAPABILITY,
    TAG_MEDIA_PLAYBACK_STATE,
    TAG_EXT_SESSION_NONCE,
    TAG_OFFLINE_SYNC,
    TAG_CLIENT_CAPABILITIES,
    TAG_DEVICE_INFO,
    TAG_SESSION_KEY_R1_INTEGRITY,
    TAG_SESSION_KEY_R1,
    TAG_R2,
];

pub fn tag_name(tag: u64) -> &'static str {
    match tag {
        TAG_SECURITY_LEVEL_REPORT => "SecurityLevelReport",
        TAG_ANTI_REPLAY_SEED => "AntiReplaySeed",
        TAG_ASSET_ID => "AssetID",
        TAG_TRANSACTION_ID => "TransactionID",
        TAG_PROTOCOL_VERSION_USED => "ProtocolVersionUsed",
        TAG_PROTOCOL_VERSIONS_SUPPORTED => "ProtocolVersionsSupported",
        TAG_EXT_CLIENT_VERSION => "ExtClientVersion",
        TAG_EXT_DEVICE_AUTH_BLOCK => "ExtDeviceAuthBlock",
        TAG_RETURN_REQUEST => "ReturnRequest",
        TAG_STREAMING_INDICATOR => "StreamingIndicator",
        TAG_EXT_BUILD_CAPABILITY => "ExtBuildCapability",
        TAG_MEDIA_PLAYBACK_STATE => "MediaPlaybackState",
        TAG_EXT_SESSION_NONCE => "ExtSessionNonce",
        TAG_OFFLINE_SYNC => "OfflineSync",
        TAG_CLIENT_CAPABILITIES => "ClientCapabilities",
        TAG_DEVICE_INFO => "DeviceInfo",
        TAG_SESSION_KEY_R1_INTEGRITY => "SessionKeyR1Integrity",
        TAG_SESSION_KEY_R1 => "SessionKeyR1",
        TAG_R2 => "R2",
        TAG_SUPPORTED_KEY_FORMATS => "SupportedKeyFormats",
        TAG_KEXT_DENY_LIST => "KextDenyList",
        TAG_DEVICE_IDENTITY => "DeviceIdentity",
        TAG_SKR1_V3 => "SessionKeyR1V3",
        TAG_R2_V3 => "R2V3",
        TAG_WINDOWS_EXT_CONTEXT => "WindowsExtContext",
        TAG_WINDOWS_EXT_FLAGS => "WindowsExtFlags",
        TAG_MACOS_PLATFORM_EXT => "MacosPlatformExt",
        TAG_APPLE_SILICON_ATTESTATION => "AppleSiliconAttestation",
        TAG_APPLE_SILICON_CHIP_ID => "AppleSiliconChipId",
        _ => "PaddingDecoy",
    }
}

pub fn is_known_semantic_tag(tag: u64) -> bool {
    ALL_SEMANTIC_TAGS.contains(&tag)
}

pub const CONST_SECURITY_LEVEL_REPORT: [u8; 20] = [
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x32, 0xF0, 0x00, 0x49, 0x66, 0xA5, 0xC4, 0xF8,
    0x00, 0x00, 0x00, 0x00,
];
pub const CONST_PROTOCOL_VERSION_USED: [u8; 4] = [0x00, 0x00, 0x00, 0x01];
pub const CONST_PROTOCOL_VERSIONS_SUPPORTED: [u8; 4] = [0x00, 0x00, 0x00, 0x01];
pub const CONST_EXT_CLIENT_VERSION: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x0A,
];
pub const CONST_EXT_DEVICE_AUTH_HEADER: [u8; 8] = [0x00, 0x00, 0x00, 0x02, 0x00, 0x00, 0x00, 0x50];
pub const CONST_EXT_BUILD_CAPABILITY: [u8; 8] = [0x00, 0x00, 0x00, 0x01, 0x8A, 0x44, 0x7B, 0x20];
pub const CONST_PLAYBACK_STATE_READY_TO_START: u32 = 0xF4DE_E5A2;
pub const CONST_PLAYBACK_STATE_UNREGISTERED: u32 = 0x5991_BF20;
pub const CONST_PLAYBACK_STATE_WORD: u32 = CONST_PLAYBACK_STATE_READY_TO_START;
pub const CONST_OFFLINE_SYNC_VERSION: [u8; 4] = [0x00, 0x00, 0x00, 0x00];
pub const CONST_CLIENT_CAPABILITIES: [u8; 16] = [
    0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x5F,
];
pub const CONST_DEVICE_INFO: [u8; 16] = [
    0x61, 0xF5, 0x68, 0xA4, 0x79, 0x9C, 0xEF, 0x9B, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x01,
];

/// Minimal RNG trait accepted by TLLV/field builders.
pub trait RngLike {
    fn rand_bytes(&mut self, n: usize) -> Vec<u8>;
}

pub fn os_rand_bytes(n: usize) -> Result<Vec<u8>> {
    let mut buf = vec![0u8; n];
    if n > 0 {
        getrandom::getrandom(&mut buf)
            .map_err(|e| KotoneError::Crypto(format!("getrandom failed: {e}")))?;
    }
    Ok(buf)
}

/// OS CSPRNG adapter implementing [`RngLike`].
#[derive(Debug, Default, Clone, Copy)]
pub struct OsRng;

impl RngLike for OsRng {
    fn rand_bytes(&mut self, n: usize) -> Vec<u8> {
        os_rand_bytes(n).expect("getrandom failed")
    }
}

/// Deterministic seeded MT19937 RNG implementing [`RngLike`].
#[derive(Debug, Clone)]
pub struct SeededRng {
    mt: [u32; MT_N],
    mti: usize,
}

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        let s32 = ((seed ^ (seed >> 32)) & 0xFFFF_FFFF) as u32;
        Self {
            mt: mt_init_state(s32),
            mti: MT_N,
        }
    }

    fn next_u32(&mut self) -> u32 {
        if self.mti >= MT_N {
            mt_twist(&mut self.mt);
            self.mti = 0;
        }
        let y = mt_temper(self.mt[self.mti]);
        self.mti += 1;
        y
    }
}

impl RngLike for SeededRng {
    fn rand_bytes(&mut self, n: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(n);
        while out.len() < n {
            let w = self.next_u32().to_le_bytes();
            let take = (n - out.len()).min(4);
            out.extend_from_slice(&w[..take]);
        }
        out
    }
}

/// Deterministic RNG returning a fixed byte pattern or queued byte chunks.
#[derive(Debug, Clone)]
pub struct FixedByteRng {
    pub fill_byte: u8,
    queue: Vec<Vec<u8>>,
}

impl FixedByteRng {
    pub fn new(fill_byte: u8, queue: Vec<Vec<u8>>) -> Self {
        Self { fill_byte, queue }
    }
}

impl RngLike for FixedByteRng {
    fn rand_bytes(&mut self, n: usize) -> Vec<u8> {
        if !self.queue.is_empty() {
            let chunk = self.queue.remove(0);
            assert_eq!(
                chunk.len(),
                n,
                "Queued RNG chunk length {} != requested {n}",
                chunk.len()
            );
            chunk
        } else {
            vec![self.fill_byte; n]
        }
    }
}

/// Exact geometry for a single padding/decoy TLLV block.
#[derive(Debug, Clone)]
pub struct PaddingBlockSpec {
    pub total: usize,
    pub vlen: usize,
    pub tag: Option<u64>,
}

/// Gap specification: either explicit padding blocks or raw uncaptured byte count.
#[derive(Debug, Clone)]
pub enum GapSpec {
    Blocks(Vec<PaddingBlockSpec>),
    RawBytes(usize),
}

impl Default for GapSpec {
    fn default() -> Self {
        Self::Blocks(Vec::new())
    }
}

/// Optional layout override enabling byte-exact structural alignment.
#[derive(Debug, Clone)]
pub struct StreamLayout {
    pub semantic_totals: HashMap<u64, usize>,
    pub gaps_before: Vec<GapSpec>,
    pub tail_gap: GapSpec,
    pub return_request_decoy_count: usize,
    pub include_segment2: bool,
    pub truncate_to_bytes: Option<usize>,
    pub raw_gap_fill_byte: Option<u8>,
}

impl Default for StreamLayout {
    fn default() -> Self {
        Self {
            semantic_totals: HashMap::new(),
            gaps_before: Vec::new(),
            tail_gap: GapSpec::Blocks(Vec::new()),
            return_request_decoy_count: 5,
            include_segment2: true,
            truncate_to_bytes: None,
            raw_gap_fill_byte: None,
        }
    }
}

fn align16_min(vlen: usize) -> usize {
    if vlen == 0 {
        16
    } else {
        (vlen + 15) & !15
    }
}

fn rand_u32(rng: &mut dyn RngLike) -> u32 {
    let b = rng.rand_bytes(4);
    u32::from_be_bytes(b.try_into().unwrap())
}

fn rand_int(rng: &mut dyn RngLike, lo: usize, hi: usize) -> usize {
    if hi <= lo {
        return lo;
    }
    let span = hi - lo + 1;
    lo + ((rand_u32(rng) as usize) % span)
}

fn rand_decoy_tag(rng: &mut dyn RngLike, used: &mut HashSet<u64>) -> u64 {
    for attempt in 0u64..16 {
        let b = rng.rand_bytes(8);
        let mut t = u64::from_be_bytes(b.try_into().unwrap());
        if attempt > 0 {
            t ^= attempt.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        }
        if !is_known_semantic_tag(t) && !used.contains(&t) && t != 0 {
            used.insert(t);
            return t;
        }
    }
    let mut t = 0x5A5A_5A5A_5A5A_5A5Au64 ^ (used.len() as u64);
    while is_known_semantic_tag(t) || used.contains(&t) || t == 0 {
        t = t.wrapping_add(1);
    }
    used.insert(t);
    t
}

fn pack_tllv(tag: u64, value: &[u8], total: usize, rng: &mut dyn RngLike) -> Result<Vec<u8>> {
    let vlen = value.len();
    if total % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "TLLV 0x{tag:016x}: total={total} is not a multiple of 16"
        )));
    }
    if total < vlen {
        return Err(KotoneError::InvalidInput(format!(
            "TLLV 0x{tag:016x}: total={total} < vlen={vlen}"
        )));
    }
    let pad_len = total - vlen;
    let mut out = Vec::with_capacity(16 + total);
    out.extend_from_slice(&tag.to_be_bytes());
    out.extend_from_slice(&(total as u32).to_be_bytes());
    out.extend_from_slice(&(vlen as u32).to_be_bytes());
    out.extend_from_slice(value);
    if pad_len > 0 {
        out.extend_from_slice(&rng.rand_bytes(pad_len));
    }
    Ok(out)
}

fn generate_default_layout(
    rng: &mut dyn RngLike,
    emitted_tags: &[u64],
    return_request_decoy_count: usize,
) -> StreamLayout {
    let mut gaps_before: Vec<Vec<PaddingBlockSpec>> = Vec::with_capacity(emitted_tags.len());
    for (i, _) in emitted_tags.iter().enumerate() {
        if i == 0 {
            gaps_before.push(Vec::new());
            continue;
        }
        let n_dec = if i <= 8 {
            rand_int(rng, 1, 3)
        } else {
            rand_int(rng, 0, 3)
        };
        let mut gap_specs = Vec::with_capacity(n_dec);
        for _ in 0..n_dec {
            let vlen = rand_int(rng, 0, 80);
            let extra = rand_int(rng, 0, 6) * 16;
            let tot = align16_min(vlen) + extra;
            gap_specs.push(PaddingBlockSpec {
                total: tot,
                vlen,
                tag: None,
            });
        }
        gaps_before.push(gap_specs);
    }

    if let Some(rr_idx) = emitted_tags.iter().position(|&t| t == TAG_RETURN_REQUEST) {
        if rr_idx > 0 {
            let mut preceding: usize = gaps_before[..=rr_idx].iter().map(|g| g.len()).sum();
            while preceding < return_request_decoy_count {
                let vlen = rand_int(rng, 4, 48);
                gaps_before[1].push(PaddingBlockSpec {
                    total: align16_min(vlen) + 16,
                    vlen,
                    tag: None,
                });
                preceding += 1;
            }
        }
    }

    let n_tail = rand_int(rng, 1, 3);
    let mut tail_specs = Vec::with_capacity(n_tail);
    for _ in 0..n_tail {
        let vl = rand_int(rng, 0, 64);
        let tot = align16_min(vl) + rand_int(rng, 0, 4) * 16;
        tail_specs.push(PaddingBlockSpec {
            total: tot,
            vlen: vl,
            tag: None,
        });
    }

    StreamLayout {
        semantic_totals: HashMap::new(),
        gaps_before: gaps_before.into_iter().map(GapSpec::Blocks).collect(),
        tail_gap: GapSpec::Blocks(tail_specs),
        return_request_decoy_count,
        include_segment2: true,
        truncate_to_bytes: None,
        raw_gap_fill_byte: None,
    }
}

/// Optional parameters for [`build_tllv_stream`].
#[derive(Default)]
pub struct TllvStreamOptions<'a> {
    pub layout: Option<StreamLayout>,
    pub return_request_decoy_count: Option<usize>,
    pub ext_device_auth_body: Option<&'a [u8]>,
    pub session_key_r1_integrity: Option<&'a [u8]>,
    pub session_key_r1: Option<&'a [u8]>,
    pub r2: Option<&'a [u8]>,
    pub playback_state: Option<u32>,
    pub include_segment2: Option<bool>,
}

/// Build an SPC plaintext TLLV stream.
pub fn build_tllv_stream(
    key_uri: &str,
    adam_id: u64,
    movie_id: u64,
    now: u32,
    rng: Option<&mut dyn RngLike>,
    opts: TllvStreamOptions<'_>,
) -> Result<Vec<u8>> {
    let _ = adam_id;
    let mut default_os_rng = OsRng;
    let rng: &mut dyn RngLike = rng.unwrap_or(&mut default_os_rng);

    let use_seg2 = opts
        .layout
        .as_ref()
        .map(|l| l.include_segment2)
        .unwrap_or_else(|| opts.include_segment2.unwrap_or(true));
    let emitted_tags: &[u64] = if use_seg2 {
        &ALL_SEMANTIC_TAGS
    } else {
        &SEGMENT1_TAGS
    };
    let rr_decoy_cnt = opts
        .layout
        .as_ref()
        .map(|l| l.return_request_decoy_count)
        .unwrap_or_else(|| opts.return_request_decoy_count.unwrap_or(5));

    let layout = match opts.layout {
        Some(l) => l,
        None => generate_default_layout(rng, emitted_tags, rr_decoy_cnt),
    };

    let mut used_tags: HashSet<u64> = ALL_SEMANTIC_TAGS.iter().copied().collect();
    let mut rendered_gaps: Vec<Vec<u8>> = Vec::with_capacity(emitted_tags.len());
    let mut decoy_tags_before_rr: Vec<u64> = Vec::new();
    let rr_pos = emitted_tags
        .iter()
        .position(|&t| t == TAG_RETURN_REQUEST)
        .unwrap_or(emitted_tags.len());

    for i in 0..emitted_tags.len() {
        let gap = layout.gaps_before.get(i);
        match gap {
            Some(GapSpec::RawBytes(g)) => {
                if *g > 0 {
                    let fill = match layout.raw_gap_fill_byte {
                        Some(b) => vec![b; *g],
                        None => rng.rand_bytes(*g),
                    };
                    rendered_gaps.push(fill);
                } else {
                    rendered_gaps.push(Vec::new());
                }
            }
            Some(GapSpec::Blocks(specs)) => {
                let mut buf = Vec::new();
                for spec in specs {
                    let dtag = spec.tag.unwrap_or_else(|| rand_decoy_tag(rng, &mut used_tags));
                    used_tags.insert(dtag);
                    if i <= rr_pos {
                        decoy_tags_before_rr.push(dtag);
                    }
                    let dval = if spec.vlen > 0 {
                        rng.rand_bytes(spec.vlen)
                    } else {
                        Vec::new()
                    };
                    buf.extend_from_slice(&pack_tllv(dtag, &dval, spec.total, rng)?);
                }
                rendered_gaps.push(buf);
            }
            None => rendered_gaps.push(Vec::new()),
        }
    }

    let mut rr_decoys: Vec<u64> = Vec::with_capacity(rr_decoy_cnt);
    let mut pool = decoy_tags_before_rr;
    while rr_decoys.len() < rr_decoy_cnt && !pool.is_empty() {
        let pick = rand_int(rng, 0, pool.len() - 1);
        rr_decoys.push(pool.remove(pick));
    }
    while rr_decoys.len() < rr_decoy_cnt {
        rr_decoys.push(rand_decoy_tag(rng, &mut used_tags));
    }

    let ext80 = match opts.ext_device_auth_body {
        Some(b) => {
            if b.len() != 80 {
                return Err(KotoneError::InvalidInput(format!(
                    "ext_device_auth_body must be 80 bytes, got {}",
                    b.len()
                )));
            }
            b.to_vec()
        }
        None => rng.rand_bytes(80),
    };
    let r1_int_val = match opts.session_key_r1_integrity {
        Some(b) => {
            if b.len() != 16 {
                return Err(KotoneError::InvalidInput(format!(
                    "session_key_r1_integrity must be 16 bytes, got {}",
                    b.len()
                )));
            }
            b.to_vec()
        }
        None => rng.rand_bytes(16),
    };
    let r1_val = match opts.session_key_r1 {
        Some(b) => {
            if b.len() != 112 {
                return Err(KotoneError::InvalidInput(format!(
                    "session_key_r1 must be 112 bytes, got {}",
                    b.len()
                )));
            }
            b.to_vec()
        }
        None => rng.rand_bytes(112),
    };
    let r2_val = match opts.r2 {
        Some(b) => {
            if b.len() != 21 {
                return Err(KotoneError::InvalidInput(format!(
                    "r2 must be 21 bytes, got {}",
                    b.len()
                )));
            }
            b.to_vec()
        }
        None => rng.rand_bytes(21),
    };

    let playback_state = opts
        .playback_state
        .unwrap_or(CONST_PLAYBACK_STATE_READY_TO_START);

    let mut ext_auth_full = Vec::with_capacity(88);
    ext_auth_full.extend_from_slice(&CONST_EXT_DEVICE_AUTH_HEADER);
    ext_auth_full.extend_from_slice(&ext80);

    let mut rr_val = Vec::with_capacity(24 + rr_decoys.len() * 8);
    rr_val.extend_from_slice(&TAG_ASSET_ID.to_be_bytes());
    rr_val.extend_from_slice(&TAG_TRANSACTION_ID.to_be_bytes());
    rr_val.extend_from_slice(&TAG_EXT_SESSION_NONCE.to_be_bytes());
    for t in rr_decoys {
        rr_val.extend_from_slice(&t.to_be_bytes());
    }

    let mut mps_val = Vec::with_capacity(16);
    mps_val.extend_from_slice(&now.to_be_bytes());
    mps_val.extend_from_slice(&playback_state.to_be_bytes());
    mps_val.extend_from_slice(&movie_id.to_be_bytes());

    let mut offline_val = Vec::with_capacity(40);
    offline_val.extend_from_slice(&CONST_OFFLINE_SYNC_VERSION);
    offline_val.extend_from_slice(&rng.rand_bytes(36));

    let mut semantic_values: HashMap<u64, Vec<u8>> = HashMap::with_capacity(19);
    semantic_values.insert(TAG_SECURITY_LEVEL_REPORT, CONST_SECURITY_LEVEL_REPORT.to_vec());
    semantic_values.insert(TAG_ANTI_REPLAY_SEED, rng.rand_bytes(16));
    semantic_values.insert(TAG_ASSET_ID, key_uri.as_bytes().to_vec());
    semantic_values.insert(TAG_TRANSACTION_ID, rng.rand_bytes(8));
    semantic_values.insert(TAG_PROTOCOL_VERSION_USED, CONST_PROTOCOL_VERSION_USED.to_vec());
    semantic_values.insert(
        TAG_PROTOCOL_VERSIONS_SUPPORTED,
        CONST_PROTOCOL_VERSIONS_SUPPORTED.to_vec(),
    );
    semantic_values.insert(TAG_EXT_CLIENT_VERSION, CONST_EXT_CLIENT_VERSION.to_vec());
    semantic_values.insert(TAG_EXT_DEVICE_AUTH_BLOCK, ext_auth_full);
    semantic_values.insert(TAG_RETURN_REQUEST, rr_val);
    semantic_values.insert(TAG_STREAMING_INDICATOR, rng.rand_bytes(8));
    semantic_values.insert(TAG_EXT_BUILD_CAPABILITY, CONST_EXT_BUILD_CAPABILITY.to_vec());
    semantic_values.insert(TAG_MEDIA_PLAYBACK_STATE, mps_val);
    semantic_values.insert(TAG_EXT_SESSION_NONCE, rng.rand_bytes(8));
    semantic_values.insert(TAG_OFFLINE_SYNC, offline_val);
    semantic_values.insert(TAG_CLIENT_CAPABILITIES, CONST_CLIENT_CAPABILITIES.to_vec());
    semantic_values.insert(TAG_DEVICE_INFO, CONST_DEVICE_INFO.to_vec());
    semantic_values.insert(TAG_SESSION_KEY_R1_INTEGRITY, r1_int_val);
    semantic_values.insert(TAG_SESSION_KEY_R1, r1_val);
    semantic_values.insert(TAG_R2, r2_val);

    let mut out = Vec::new();
    for (i, &tag) in emitted_tags.iter().enumerate() {
        out.extend_from_slice(&rendered_gaps[i]);
        let val = &semantic_values[&tag];
        let total = if let Some(&t) = layout.semantic_totals.get(&tag) {
            t
        } else {
            let extra_blocks = rand_int(rng, 0, 10);
            align16_min(val.len()) + extra_blocks * 16
        };
        out.extend_from_slice(&pack_tllv(tag, val, total, rng)?);
    }

    match &layout.tail_gap {
        GapSpec::RawBytes(tg) => {
            if *tg > 0 {
                let fill = match layout.raw_gap_fill_byte {
                    Some(b) => vec![b; *tg],
                    None => rng.rand_bytes(*tg),
                };
                out.extend_from_slice(&fill);
            }
        }
        GapSpec::Blocks(specs) => {
            for spec in specs {
                let dtag = spec.tag.unwrap_or_else(|| rand_decoy_tag(rng, &mut used_tags));
                used_tags.insert(dtag);
                let dval = if spec.vlen > 0 {
                    rng.rand_bytes(spec.vlen)
                } else {
                    Vec::new()
                };
                out.extend_from_slice(&pack_tllv(dtag, &dval, spec.total, rng)?);
            }
        }
    }

    if let Some(trunc) = layout.truncate_to_bytes {
        out.truncate(trunc);
    }
    Ok(out)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TllvBlock {
    pub index: usize,
    pub offset: usize,
    pub tag: u64,
    pub tag_hex: String,
    pub name: String,
    pub is_semantic: bool,
    pub total: usize,
    pub vlen: usize,
    pub value: Vec<u8>,
    pub pad: Vec<u8>,
}

/// Parse a complete (non-sparse) plaintext TLLV stream into block structs.
pub fn parse_tllv_stream(data: &[u8]) -> Result<Vec<TllvBlock>> {
    let mut off = 0usize;
    let mut blocks = Vec::new();
    let mut idx = 0usize;
    while off < data.len() {
        if off + 16 > data.len() {
            return Err(KotoneError::InvalidInput(format!(
                "Truncated TLLV header at offset {off}"
            )));
        }
        let tag = u64::from_be_bytes(data[off..off + 8].try_into().unwrap());
        let total = u32::from_be_bytes(data[off + 8..off + 12].try_into().unwrap()) as usize;
        let vlen = u32::from_be_bytes(data[off + 12..off + 16].try_into().unwrap()) as usize;
        if total % 16 != 0 || total < vlen || off + 16 + total > data.len() {
            return Err(KotoneError::InvalidInput(format!(
                "Invalid TLLV at offset {off}: tag=0x{tag:016x}, total={total}, vlen={vlen}, len={}",
                data.len()
            )));
        }
        let val = data[off + 16..off + 16 + vlen].to_vec();
        let pad = data[off + 16 + vlen..off + 16 + total].to_vec();
        blocks.push(TllvBlock {
            index: idx,
            offset: off,
            tag,
            tag_hex: format!("0x{tag:016x}"),
            name: tag_name(tag).to_string(),
            is_semantic: is_known_semantic_tag(tag),
            total,
            vlen,
            value: val,
            pad,
        });
        off += 16 + total;
        idx += 1;
    }
    Ok(blocks)
}

/// Return list of `(start, end, category)` deterministic byte intervals inside a semantic TLLV value.
pub fn deterministic_value_ranges(tag: u64, vlen: usize) -> Vec<(usize, usize, &'static str)> {
    match tag {
        TAG_SECURITY_LEVEL_REPORT
        | TAG_PROTOCOL_VERSION_USED
        | TAG_PROTOCOL_VERSIONS_SUPPORTED
        | TAG_EXT_CLIENT_VERSION
        | TAG_EXT_BUILD_CAPABILITY
        | TAG_CLIENT_CAPABILITIES
        | TAG_DEVICE_INFO => vec![(0, vlen, "constant")],
        TAG_ASSET_ID => vec![(0, vlen, "input:keyUri")],
        TAG_EXT_DEVICE_AUTH_BLOCK => vec![(0, vlen.min(8), "constant:header")],
        TAG_RETURN_REQUEST => vec![(0, vlen.min(24), "constant:fixed_3_tags")],
        TAG_MEDIA_PLAYBACK_STATE => vec![
            (0, vlen.min(4), "time:now_u32"),
            (4, vlen.min(8), "constant:state_word"),
            (8, vlen.min(16), "input:movieId_u64"),
        ],
        TAG_OFFLINE_SYNC => vec![(0, vlen.min(4), "constant:version_0")],
        _ => Vec::new(),
    }
}

/// Build a [`StreamLayout`] from a complete parsed block list.
pub fn extract_layout_from_full_blocks(blocks: &[TllvBlock]) -> StreamLayout {
    let mut sem_totals = HashMap::new();
    let mut gaps_before = Vec::new();
    let mut cur_pads = Vec::new();
    let mut rr_decoy_count = 5usize;

    for b in blocks {
        if is_known_semantic_tag(b.tag) {
            sem_totals.insert(b.tag, b.total);
            gaps_before.push(GapSpec::Blocks(std::mem::take(&mut cur_pads)));
            if b.tag == TAG_RETURN_REQUEST {
                rr_decoy_count = (b.vlen.saturating_sub(24)) / 8;
            }
        } else {
            cur_pads.push(PaddingBlockSpec {
                total: b.total,
                vlen: b.vlen,
                tag: None,
            });
        }
    }

    StreamLayout {
        semantic_totals: sem_totals,
        gaps_before,
        tail_gap: GapSpec::Blocks(cur_pads),
        return_request_decoy_count: rr_decoy_count,
        include_segment2: true,
        truncate_to_bytes: None,
        raw_gap_fill_byte: None,
    }
}

/// Pack one 16-byte-aligned TLLV block with random tail padding.
pub fn pack_tllv_block(
    tag: u64,
    value: &[u8],
    rng: &mut dyn RngLike,
    min_total: usize,
) -> Vec<u8> {
    let vlen = value.len();
    let base_total = if vlen > 0 {
        ((vlen + 15) / 16) * 16
    } else {
        16
    };
    let mut total = base_total.max(min_total);
    if total % 16 != 0 {
        total = ((total + 15) / 16) * 16;
    }
    let pad_len = total - vlen;
    let mut out = Vec::with_capacity(16 + total);
    out.extend_from_slice(&tag.to_be_bytes());
    out.extend_from_slice(&(total as u32).to_be_bytes());
    out.extend_from_slice(&(vlen as u32).to_be_bytes());
    out.extend_from_slice(value);
    if pad_len > 0 {
        out.extend_from_slice(&rng.rand_bytes(pad_len));
    }
    out
}
