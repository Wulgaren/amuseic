//! High-level orchestration: build one complete, self-verified SPC v2/v3 message.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use rsa::RsaPrivateKey;
use serde::{Deserialize, Serialize};

use crate::container::{
    build_spc, build_spc_v3_container, parse_spc, parse_spc_v3_container, select_leaf_cert,
    SPC_V2_VERSION, SPC_V3_PROTOCOL_VERSION_UUID, SPC_V3_VERSION,
};
use crate::error::{KotoneError, Result};
use crate::fields::{build_ext_device_auth_body, decrypt_ext_device_auth_body, sample_default_layout};
use crate::movieid::{generate_movie_id, is_valid_movie_id};
use crate::options::{transform_tllv_stream, SpcTllvOptions, SpcTllvOptionsDescription};
use crate::session_key::{
    build_session_key_r1, derive_hu_from_config, dfunc, verify_session_key_r1, SessionKeyR1Inputs,
};
use crate::tllv::{
    build_tllv_stream, os_rand_bytes, parse_tllv_stream, OsRng, RngLike, SeededRng, TllvBlock,
    TllvStreamOptions,
};
use crate::container::aes128_cbc_decrypt_nopad;

pub const SEED_TLLV: u64 = 0x544C_4C56;
pub const SEED_EXT: u64 = 0x4558_5441;
pub const SEED_R1: u64 = 0x5231_4446;
pub const SEED_SPCK: u64 = 0x5350_434B;
pub const SEED_IV: u64 = 0x4441_5441;

/// Every input needed to build one SPC v2 message.
#[derive(Debug, Clone)]
pub struct SpcRequest {
    pub cert_der: Vec<u8>,
    pub key_uri: String,
    pub adam_id: u64,
    pub movie_id: Option<u64>,
    pub now: Option<u32>,
    pub seed: Option<u64>,
    pub spck: Option<Vec<u8>>,
    pub data_iv: Option<Vec<u8>>,
    pub r2: Option<Vec<u8>>,
    pub session_key_r1: Option<Vec<u8>>,
    pub session_key_r1_integrity: Option<Vec<u8>>,
    pub sk: Option<Vec<u8>>,
    pub hu: Option<Vec<u8>>,
    pub r1: Option<Vec<u8>>,
    pub r1_iv: Option<Vec<u8>>,
    pub config: Option<String>,
    pub ext_device_auth_body: Option<Vec<u8>>,
    pub ext_nonce16: Option<Vec<u8>>,
    pub ext_tail32: Option<Vec<u8>>,
}

impl SpcRequest {
    pub fn new(cert_der: Vec<u8>, key_uri: impl Into<String>) -> Self {
        Self {
            cert_der,
            key_uri: key_uri.into(),
            adam_id: 0,
            movie_id: None,
            now: None,
            seed: None,
            spck: None,
            data_iv: None,
            r2: None,
            session_key_r1: None,
            session_key_r1_integrity: None,
            sk: None,
            hu: None,
            r1: None,
            r1_iv: None,
            config: None,
            ext_device_auth_body: None,
            ext_nonce16: None,
            ext_tail32: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelfChecksSummary {
    pub container_roundtrip: bool,
    pub r1_integrity: bool,
    pub ext_device_auth: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpcSummary {
    pub total_len: usize,
    pub header_len: usize,
    pub version: u32,
    pub reserved: u32,
    pub data_iv: String,
    pub cert_hash: String,
    pub leaf_cert_index: usize,
    pub leaf_cert_offset: usize,
    pub leaf_cert_len: usize,
    pub payload_len: usize,
    pub payload_blocks_16b: usize,
    pub tllv_total_blocks: usize,
    pub tllv_semantic_blocks: usize,
    pub tllv_padding_blocks: usize,
    pub movie_id: String,
    pub movie_id_valid: bool,
    pub adam_id: u64,
    pub key_uri: String,
    pub now: u32,
    pub seed: Option<u64>,
    pub self_check_valid: bool,
    pub self_checks: SelfChecksSummary,
    pub r2_hex: String,
    pub dask_hex: String,
    pub r1_integrity_hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tllv_options: Option<SpcTllvOptionsDescription>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub spc_version: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub container_len: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub has_video_session_key: Option<bool>,
}

#[derive(Debug, Clone)]
pub struct SpcResult {
    pub data: Vec<u8>,
    pub tllv: Vec<u8>,
    pub summary: SpcSummary,
}

fn require_len<'a>(value: &'a [u8], n: usize, name: &str) -> Result<&'a [u8]> {
    if value.len() != n {
        return Err(KotoneError::InvalidInput(format!(
            "{name} must be {n} bytes, got {}",
            value.len()
        )));
    }
    Ok(value)
}

pub struct SessionBlockMeta {
    pub r2_hex: String,
    pub dask_hex: String,
    pub r1_integrity_hex: String,
}

pub fn build_session_block(
    request: &SpcRequest,
    mut r1_rng: Option<&mut dyn RngLike>,
) -> Result<(Vec<u8>, Vec<u8>, [u8; 16], SessionBlockMeta)> {
    let r2 = match &request.r2 {
        Some(v) => require_len(v, 21, "r2")?.to_vec(),
        None => match r1_rng.as_mut() {
            Some(r) => r.rand_bytes(21),
            None => os_rand_bytes(21)?,
        },
    };

    let (r1_blob, r1_int): (Vec<u8>, [u8; 16]) = if let Some(blob) = &request.session_key_r1 {
        let blob = require_len(blob, 112, "session_key_r1")?.to_vec();
        let int_arr: [u8; 16] = match &request.session_key_r1_integrity {
            Some(v) => require_len(v, 16, "session_key_r1_integrity")?.try_into().unwrap(),
            None => {
                let dask = dfunc(&r2)?;
                let pt96 = aes128_cbc_decrypt_nopad(&dask, &blob[..16], &blob[16..112])?;
                pt96[80..96].try_into().unwrap()
            }
        };
        (blob, int_arr)
    } else {
        let derived_hu;
        let hu_slice: Option<&[u8]> = if let Some(hu) = &request.hu {
            Some(hu.as_slice())
        } else if let Some(cfg) = &request.config {
            derived_hu = derive_hu_from_config(Some(cfg), None);
            Some(&derived_hu)
        } else {
            None
        };
        build_session_key_r1(
            &r2,
            SessionKeyR1Inputs {
                sk: request.sk.as_deref(),
                hu: hu_slice,
                r1: request.r1.as_deref(),
                iv: request.r1_iv.as_deref(),
                integrity: request.session_key_r1_integrity.as_deref(),
            },
            r1_rng,
        )?
    };

    let check = verify_session_key_r1(&r2, &r1_blob, &r1_int)?;
    if !check.valid {
        return Err(KotoneError::VerificationFailed(
            "SessionKeyR1 failed the D(R2) AES-128-CBC integrity self-check".into(),
        ));
    }

    let meta = SessionBlockMeta {
        r2_hex: hex::encode(&r2),
        dask_hex: check.dask_hex,
        r1_integrity_hex: hex::encode(r1_int),
    };
    Ok((r2, r1_blob, r1_int, meta))
}

/// Build one SPC v2 message and run the full self-verification chain.
pub fn generate(request: &SpcRequest) -> Result<SpcResult> {
    if request.key_uri.is_empty() {
        return Err(KotoneError::InvalidInput("key_uri must not be empty".into()));
    }
    if request.cert_der.is_empty() {
        return Err(KotoneError::InvalidInput(
            "cert_der must be non-empty bytes".into(),
        ));
    }

    let leaf = select_leaf_cert(&request.cert_der)?;

    let (mut tllv_seeded, mut ext_seeded, mut r1_seeded);
    let (mut tllv_os, mut ext_os) = (OsRng, OsRng);
    let (tllv_rng, ext_rng, r1_rng): (&mut dyn RngLike, &mut dyn RngLike, Option<&mut dyn RngLike>) =
        if let Some(seed) = request.seed {
            tllv_seeded = SeededRng::new(seed ^ SEED_TLLV);
            ext_seeded = SeededRng::new(seed ^ SEED_EXT);
            r1_seeded = SeededRng::new(seed ^ SEED_R1);
            (&mut tllv_seeded, &mut ext_seeded, Some(&mut r1_seeded))
        } else {
            (&mut tllv_os, &mut ext_os, None)
        };

    let (r2, r1_blob, r1_int, r1_meta) = build_session_block(request, r1_rng)?;

    let spck = match &request.spck {
        Some(v) => require_len(v, 16, "spck")?.to_vec(),
        None => match request.seed {
            Some(seed) => SeededRng::new(seed ^ SEED_SPCK).rand_bytes(16),
            None => os_rand_bytes(16)?,
        },
    };
    let data_iv = match &request.data_iv {
        Some(v) => require_len(v, 16, "data_iv")?.to_vec(),
        None => match request.seed {
            Some(seed) => SeededRng::new(seed ^ SEED_IV).rand_bytes(16),
            None => os_rand_bytes(16)?,
        },
    };
    let movie_id = match request.movie_id {
        Some(m) => m,
        None => match request.seed {
            Some(seed) => generate_movie_id(Some((seed & 0xFFFF_FFFF) as u32))?,
            None => generate_movie_id(None)?,
        },
    };
    let now_ts = request.now.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs() as u32
    });

    let ext80 = match &request.ext_device_auth_body {
        Some(b) => require_len(b, 80, "ext_device_auth_body")?.to_vec(),
        None => build_ext_device_auth_body(
            &request.cert_der,
            request.ext_nonce16.as_deref(),
            request.ext_tail32.as_deref(),
            Some(ext_rng),
        )?,
    };
    let ext_check = decrypt_ext_device_auth_body(&ext80, Some(&request.cert_der))?;
    if !ext_check.valid {
        return Err(KotoneError::VerificationFailed(format!(
            "ExtDeviceAuthBlock body failed the K_EXT/IV_EXT self-check: {:?}",
            ext_check.checks
        )));
    }

    let layout = sample_default_layout(request.key_uri.len(), tllv_rng);
    let tllv_bytes = build_tllv_stream(
        &request.key_uri,
        request.adam_id,
        movie_id,
        now_ts,
        Some(tllv_rng),
        TllvStreamOptions {
            layout: Some(layout),
            ext_device_auth_body: Some(&ext80),
            session_key_r1_integrity: Some(&r1_int),
            session_key_r1: Some(&r1_blob),
            r2: Some(&r2),
            ..Default::default()
        },
    )?;

    let spc_bytes = build_spc(&tllv_bytes, &request.cert_der, Some(&spck), Some(&data_iv))?;
    let parsed = parse_spc(
        &spc_bytes,
        Some(&request.cert_der),
        None,
        Some(&spck),
        None,
    )?;
    if !parsed.valid {
        return Err(KotoneError::VerificationFailed(format!(
            "Generated SPC failed the container self-check: {:?}",
            parsed.checks
        )));
    }
    let plain = parsed.plaintext_tllv.as_deref().ok_or_else(|| {
        KotoneError::VerificationFailed("Generated SPC missing plaintext TLLV".into())
    })?;
    if plain != tllv_bytes.as_slice() {
        return Err(KotoneError::VerificationFailed(
            "Generated SPC failed the AES-128-CBC round-trip verification".into(),
        ));
    }

    let blocks = parse_tllv_stream(plain)?;
    let sem_count = blocks.iter().filter(|b| b.is_semantic).count();

    let summary = SpcSummary {
        total_len: parsed.total_len,
        header_len: parsed.header_len,
        version: parsed.version,
        reserved: parsed.reserved,
        data_iv: parsed.data_iv_hex,
        cert_hash: parsed.cert_hash_hex,
        leaf_cert_index: leaf.index,
        leaf_cert_offset: leaf.offset,
        leaf_cert_len: leaf.length,
        payload_len: parsed.payload_len,
        payload_blocks_16b: parsed.payload_len / 16,
        tllv_total_blocks: blocks.len(),
        tllv_semantic_blocks: sem_count,
        tllv_padding_blocks: blocks.len() - sem_count,
        movie_id: format!("0x{movie_id:016x}"),
        movie_id_valid: is_valid_movie_id(movie_id),
        adam_id: request.adam_id,
        key_uri: request.key_uri.clone(),
        now: now_ts,
        seed: request.seed,
        self_check_valid: true,
        self_checks: SelfChecksSummary {
            container_roundtrip: true,
            r1_integrity: true,
            ext_device_auth: true,
        },
        r2_hex: r1_meta.r2_hex,
        dask_hex: r1_meta.dask_hex,
        r1_integrity_hex: r1_meta.r1_integrity_hex,
        output: None,
        tllv_options: None,
        spc_version: None,
        container_len: None,
        has_video_session_key: None,
    };

    Ok(SpcResult {
        data: spc_bytes,
        tllv: tllv_bytes,
        summary,
    })
}

/// Build an SPC message, write it to `output` and return the summary.
pub fn generate_to_file(request: &SpcRequest, output: impl AsRef<Path>) -> Result<SpcSummary> {
    let mut result = generate(request)?;
    let out_path = output.as_ref();
    if let Some(parent) = out_path.parent() {
        if !parent.as_os_str().is_empty() && parent != Path::new(".") {
            fs::create_dir_all(parent)?;
        }
    }
    fs::write(out_path, &result.data)?;
    result.summary.output = Some(out_path.display().to_string());
    Ok(result.summary)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectBlockSummary {
    pub index: usize,
    pub offset: usize,
    pub tag: String,
    pub name: String,
    pub is_semantic: bool,
    pub total: usize,
    pub vlen: usize,
    pub value_hex: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectResult {
    pub total_len: usize,
    pub header_len: usize,
    pub version: u32,
    pub reserved: u32,
    pub data_iv: Option<String>,
    pub wrapped_key: String,
    pub cert_hash: String,
    pub payload_len: usize,
    pub checks: BTreeMap<String, bool>,
    pub valid: bool,
    pub decrypted: bool,
    pub blocks: Option<Vec<InspectBlockSummary>>,
    #[serde(skip)]
    pub tllvs: Option<Vec<TllvBlock>>,
}

fn summarize_blocks(raw_tllvs: &[TllvBlock]) -> Vec<InspectBlockSummary> {
    raw_tllvs
        .iter()
        .map(|b| InspectBlockSummary {
            index: b.index,
            offset: b.offset,
            tag: b.tag_hex.clone(),
            name: b.name.clone(),
            is_semantic: b.is_semantic,
            total: b.total,
            vlen: b.vlen,
            value_hex: hex::encode(&b.value),
        })
        .collect()
}

/// Parse an SPC v2 or v3 message, returning a JSON-friendly summary and its TLLV blocks.
pub fn inspect_spc(
    data: &[u8],
    expected_cert_der: Option<&[u8]>,
    spck: Option<&[u8]>,
    private_key: Option<&RsaPrivateKey>,
) -> Result<InspectResult> {
    if data.len() >= 4 && u32::from_be_bytes(data[0..4].try_into().unwrap()) == SPC_V3_VERSION {
        let parsed_v3 = parse_spc_v3_container(data, expected_cert_der, spck, private_key)?;
        let (tllvs, blocks) = match &parsed_v3.plaintext_tllv {
            Some(plain) => {
                let raw_tllvs = parse_tllv_stream(plain)?;
                let sum = summarize_blocks(&raw_tllvs);
                (Some(raw_tllvs), Some(sum))
            }
            None => (None, None),
        };
        return Ok(InspectResult {
            total_len: data.len(),
            header_len: crate::container::SPC_V3_HEADER_LEN,
            version: parsed_v3.version.unwrap_or(SPC_V3_VERSION),
            reserved: parsed_v3.reserved.unwrap_or(0),
            data_iv: parsed_v3.data_iv.map(hex::encode),
            wrapped_key: hex::encode(&parsed_v3.wrapped_key),
            cert_hash: parsed_v3
                .cert_hash_256
                .map(hex::encode)
                .unwrap_or_default(),
            payload_len: parsed_v3.payload_length,
            checks: parsed_v3.checks,
            valid: parsed_v3.valid,
            decrypted: parsed_v3.plaintext_tllv.is_some(),
            blocks,
            tllvs,
        });
    }

    let parsed = parse_spc(data, expected_cert_der, None, spck, private_key)?;
    let (tllvs, blocks) = match &parsed.plaintext_tllv {
        Some(plain) => {
            let raw_tllvs = parse_tllv_stream(plain)?;
            let sum = summarize_blocks(&raw_tllvs);
            (Some(raw_tllvs), Some(sum))
        }
        None => (None, None),
    };
    Ok(InspectResult {
        total_len: parsed.total_len,
        header_len: parsed.header_len,
        version: parsed.version,
        reserved: parsed.reserved,
        data_iv: Some(parsed.data_iv_hex),
        wrapped_key: parsed.wrapped_key_hex,
        cert_hash: parsed.cert_hash_hex,
        payload_len: parsed.payload_len,
        checks: parsed.checks,
        valid: parsed.valid,
        decrypted: parsed.plaintext_tllv.is_some(),
        blocks,
        tllvs,
    })
}

/// Apply [`SpcTllvOptions`] to a base SPC v2 message and repackage as SPC v2 or v3.
pub fn apply_tllv_options(
    spc_bytes: &[u8],
    cert_der: &[u8],
    spck: &[u8],
    options: &SpcTllvOptions,
    seed: Option<u64>,
    container_version: u32,
) -> Result<(Vec<u8>, Vec<u8>)> {
    let parsed = parse_spc(spc_bytes, None, None, Some(spck), None)?;
    if !parsed.valid || parsed.plaintext_tllv.is_none() {
        return Err(KotoneError::InvalidInput(
            "base SPC failed validation before TLLV alignment".into(),
        ));
    }
    let aligned_plain = transform_tllv_stream(
        parsed.plaintext_tllv.as_deref().unwrap(),
        options,
        seed,
    )?;

    if container_version == SPC_V3_VERSION {
        let (rebuilt_v3, _, _) = build_spc_v3_container(
            &aligned_plain,
            cert_der,
            Some(spck),
            &SPC_V3_PROTOCOL_VERSION_UUID,
        )?;
        let verify_v3 =
            parse_spc_v3_container(&rebuilt_v3, Some(cert_der), Some(spck), None)?;
        if !verify_v3.valid {
            return Err(KotoneError::VerificationFailed(format!(
                "aligned SPC v3 failed container validation: {:?}",
                verify_v3.checks
            )));
        }
        return Ok((rebuilt_v3, aligned_plain));
    }
    if container_version != SPC_V2_VERSION {
        return Err(KotoneError::InvalidInput(format!(
            "unsupported SPC container version: {container_version}"
        )));
    }
    let rebuilt = build_spc(&aligned_plain, cert_der, Some(spck), Some(&parsed.data_iv))?;
    let verify = parse_spc(&rebuilt, Some(cert_der), None, Some(spck), None)?;
    if !verify.valid {
        return Err(KotoneError::VerificationFailed(format!(
            "aligned SPC failed container validation: {:?}",
            verify.checks
        )));
    }
    Ok((rebuilt, aligned_plain))
}

/// Build an SPC v3 video container message aligned with Main/4K client options.
#[allow(clippy::too_many_arguments)]
pub fn build_spc_v3_video(
    cert_der: &[u8],
    key_uri: &str,
    adam_id: u64,
    config: Option<String>,
    spck: Option<&[u8]>,
    seed: Option<u64>,
    now: Option<u32>,
    tllv_options: Option<SpcTllvOptions>,
) -> Result<SpcResult> {
    let opts = tllv_options.unwrap_or_else(SpcTllvOptions::windows_v3_video);
    let spck_bytes = match spck {
        Some(s) => require_len(s, 16, "spck")?.to_vec(),
        None => match seed {
            Some(sd) => SeededRng::new(sd ^ SEED_SPCK).rand_bytes(16),
            None => os_rand_bytes(16)?,
        },
    };

    let mut req = SpcRequest::new(cert_der.to_vec(), key_uri);
    req.adam_id = adam_id;
    req.config = config;
    req.spck = Some(spck_bytes.clone());
    req.seed = seed;
    req.now = now;

    let base = generate(&req)?;
    let (v3_bytes, aligned_plain) = apply_tllv_options(
        &base.data,
        cert_der,
        &spck_bytes,
        &opts,
        seed,
        SPC_V3_VERSION,
    )?;

    let mut summary = base.summary;
    summary.tllv_options = Some(opts.describe());
    summary.spc_version = Some(SPC_V3_VERSION);
    summary.container_len = Some(v3_bytes.len());
    summary.has_video_session_key = Some(opts.r2_v3.is_some() && opts.sk_r1_v3.is_some());

    Ok(SpcResult {
        data: v3_bytes,
        tllv: aligned_plain,
        summary,
    })
}
