//! Configurable SPC TLLV options, client presets, and offline TLLV stream alignment.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::device_auth::{
    decode_macos_device_identity_value, encode_ext_device_auth_value,
    encode_macos_device_identity_from_uuid, encode_macos_device_identity_value,
    DecodedMacosDeviceIdentity, MACOS_DEVICE_IDENTITY_LEN,
};
use crate::error::{KotoneError, Result};
use crate::tllv::{
    pack_tllv_block, parse_tllv_stream, OsRng, RngLike, SeededRng,
    TAG_APPLE_SILICON_ATTESTATION, TAG_APPLE_SILICON_CHIP_ID, TAG_CLIENT_CAPABILITIES,
    TAG_DEVICE_IDENTITY, TAG_DEVICE_INFO, TAG_EXT_DEVICE_AUTH_BLOCK, TAG_KEXT_DENY_LIST,
    TAG_MACOS_PLATFORM_EXT, TAG_OFFLINE_SYNC, TAG_PROTOCOL_VERSIONS_SUPPORTED,
    TAG_PROTOCOL_VERSION_USED, TAG_R2, TAG_R2_V3, TAG_SECURITY_LEVEL_REPORT, TAG_SKR1_V3,
    TAG_STREAMING_INDICATOR, TAG_SUPPORTED_KEY_FORMATS, TAG_WINDOWS_EXT_CONTEXT,
    TAG_WINDOWS_EXT_FLAGS,
};

pub const SKR1_V3_VERSION_UUID: [u8; 16] = [
    0x6d, 0xe8, 0x4b, 0x4d, 0xcb, 0xe4, 0x28, 0xb1, 0xc3, 0xd5, 0xa6, 0xcc, 0x0d, 0xcf, 0xaa, 0x34,
];
pub const SKR1_V3_MAX_LEN: usize = 256;
pub const SKR1_V3_STD_LEN: usize = 96;
pub const R2_V3_MAX_LEN: usize = 64;
pub const R2_V3_STD_LEN: usize = 21;

pub const MACOS_PROTOCOL_VERSIONS_SUPPORTED: [u32; 3] = [1, 2, 4];
pub const MACOS_PLATFORM_EXT_LEN: usize = 8;
pub const APPLE_SILICON_CHIP_ID_LEN: usize = 28;

pub const SECURITY_LEVEL_AUDIO: u64 = 0x17D9_9D57_4EED_567D;
pub const SECURITY_LEVEL_BASELINE: u64 = 0x32F0_0049_66A5_C4F8;
pub const SECURITY_LEVEL_MAIN: u64 = 0x4E7F_D924_21D5_88B4;

pub const CAPABILITIES_BASELINE: u64 = 0x5F;
pub const CAPABILITIES_MAIN: u64 = 0x7F;

pub const DEVICE_TYPE_ANDROID: u64 = 0x61F5_68A4_799C_EF9B;
pub const DEVICE_TYPE_MAC: u64 = 0x358C_41B1_EC78_F599;
pub const DEVICE_TYPE_IOS: u64 = 0x8551_FD5E_31F4_79B3;
pub const DEVICE_TYPE_TV: u64 = 0xC150_0767_C86C_1FAE;
pub const DEVICE_TYPE_WINDOWS: u64 = 0xFFFF_FFFF_F183_2AC9;

pub const KEY_FORMAT_V1_ENCRYPTED_CK: u64 = 0x58B3_8165_AF0E_3D5A;
pub const KEY_FORMAT_EXTENDED_ALT: u64 = 0xC548_FE97_476B_5220;
pub const KEY_FORMAT_VIDEO_EXTENDED: u64 = 0x657F_8B8D_A628_EF83;
pub const DEFAULT_SUPPORTED_KEY_FORMATS: [u64; 3] = [
    KEY_FORMAT_V1_ENCRYPTED_CK,
    KEY_FORMAT_EXTENDED_ALT,
    KEY_FORMAT_VIDEO_EXTENDED,
];
pub const MACOS_SUPPORTED_KEY_FORMATS: [u64; 3] = DEFAULT_SUPPORTED_KEY_FORMATS;

pub const KEY_FORMAT_V1_ENCRYPTED_CK_WINDOWS: u64 = 0xFFFF_FFFF_AF0E_3D5A;
pub const KEY_FORMAT_EXTENDED_ALT_WINDOWS: u64 = 0x0000_0000_476B_5220;
pub const KEY_FORMAT_VIDEO_EXTENDED_WINDOWS: u64 = 0xFFFF_FFFF_A628_EF83;
pub const WINDOWS_SUPPORTED_KEY_FORMATS: [u64; 3] = [
    KEY_FORMAT_V1_ENCRYPTED_CK_WINDOWS,
    KEY_FORMAT_EXTENDED_ALT_WINDOWS,
    KEY_FORMAT_VIDEO_EXTENDED_WINDOWS,
];
pub const WINDOWS_PROTOCOL_VERSIONS_SUPPORTED: [u32; 3] = [1, 2, 4];

pub const STREAMING_INDICATOR_DEFAULT: u64 = 0xABB0_256A_3184_3974;
pub const STREAMING_INDICATOR_ALT: u64 = 0xB25E_8ADB_EE01_F4D5;
pub const STREAMING_INDICATOR_AIRPLAY: u64 = STREAMING_INDICATOR_DEFAULT;
pub const STREAMING_INDICATOR_AV_ADAPTER: u64 = STREAMING_INDICATOR_ALT;
pub const WINDOWS_EXT_CONTEXT_MAGIC: u32 = 0x87E5_AC08;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpcTllvOptionsDescription {
    pub security_level: String,
    pub capabilities: String,
    pub protocol_version_used: u32,
    pub protocol_versions_supported: Vec<u32>,
    pub supported_key_formats: Option<Vec<String>>,
    pub device_type: Option<String>,
    pub device_os_version: Option<String>,
    pub device_class: Option<u32>,
    pub kext_deny_list_version: Option<u32>,
    pub streaming_indicator: Option<String>,
    pub windows_ext_flags: Option<String>,
    pub windows_ext_context_len: Option<usize>,
    pub ext_device_auth_len: Option<usize>,
    pub device_identity_len: Option<usize>,
    pub r2_v3_len: Option<usize>,
    pub sk_r1_v3_len: Option<usize>,
    pub macos_platform_ext_len: Option<usize>,
    pub apple_silicon_attestation_len: Option<usize>,
    pub apple_silicon_chip_id_len: Option<usize>,
}

/// Configurable SPC TLLV field alignment options matching reference clients.
#[derive(Debug, Clone)]
pub struct SpcTllvOptions {
    pub security_level: u64,
    pub security_level_kdl: u32,
    pub capabilities_low: u64,
    pub capabilities_high: u64,
    pub protocol_version_used: u32,
    pub protocol_versions_supported: Vec<u32>,
    pub supported_key_formats: Option<Vec<u64>>,
    pub device_type: Option<u64>,
    pub device_os_version: u32,
    pub device_class: u32,
    pub kext_deny_list_version: Option<u32>,
    pub streaming_indicator: Option<u64>,
    pub windows_ext_flags: Option<u32>,
    pub windows_ext_context: Option<Vec<u8>>,
    pub ext_device_auth: Option<Vec<u8>>,
    pub device_identity: Option<Vec<u8>>,
    pub r2_v3: Option<Vec<u8>>,
    pub sk_r1_v3: Option<Vec<u8>>,
    pub macos_platform_ext: Option<Vec<u8>>,
    pub apple_silicon_attestation: Option<Vec<u8>>,
    pub apple_silicon_chip_id: Option<Vec<u8>>,
}

impl Default for SpcTllvOptions {
    fn default() -> Self {
        Self {
            security_level: SECURITY_LEVEL_MAIN,
            security_level_kdl: 0,
            capabilities_low: CAPABILITIES_MAIN,
            capabilities_high: 0,
            protocol_version_used: 1,
            protocol_versions_supported: vec![1, 2],
            supported_key_formats: Some(DEFAULT_SUPPORTED_KEY_FORMATS.to_vec()),
            device_type: None,
            device_os_version: 0x000F_0000,
            device_class: 1,
            kext_deny_list_version: None,
            streaming_indicator: None,
            windows_ext_flags: None,
            windows_ext_context: None,
            ext_device_auth: None,
            device_identity: None,
            r2_v3: None,
            sk_r1_v3: None,
            macos_platform_ext: None,
            apple_silicon_attestation: None,
            apple_silicon_chip_id: None,
        }
    }
}

fn require_len<'a>(value: &'a [u8], size: usize, name: &str) -> Result<&'a [u8]> {
    if value.len() != size {
        return Err(KotoneError::InvalidInput(format!("{name} must be {size} bytes")));
    }
    Ok(value)
}

impl SpcTllvOptions {
    /// Return default options aligned with the reference macOS/Main client profile.
    pub fn reference_client() -> Self {
        Self {
            security_level: SECURITY_LEVEL_MAIN,
            capabilities_low: CAPABILITIES_MAIN,
            protocol_version_used: 1,
            protocol_versions_supported: vec![1, 2],
            supported_key_formats: Some(DEFAULT_SUPPORTED_KEY_FORMATS.to_vec()),
            device_type: Some(DEVICE_TYPE_MAC),
            ..Default::default()
        }
    }

    /// Return options aligned with the Windows desktop client SPC TLLV profile.
    pub fn windows_client() -> Self {
        Self {
            security_level: SECURITY_LEVEL_MAIN,
            security_level_kdl: 0,
            capabilities_low: CAPABILITIES_MAIN,
            capabilities_high: 0,
            protocol_version_used: 1,
            protocol_versions_supported: WINDOWS_PROTOCOL_VERSIONS_SUPPORTED.to_vec(),
            supported_key_formats: Some(WINDOWS_SUPPORTED_KEY_FORMATS.to_vec()),
            device_type: Some(DEVICE_TYPE_WINDOWS),
            device_os_version: 0,
            device_class: 1,
            streaming_indicator: None,
            windows_ext_flags: Some(0),
            ..Default::default()
        }
    }

    /// Return Windows Main/4K options paired with optional SPC v3 video session-key fields.
    pub fn windows_v3_video() -> Self {
        Self {
            protocol_version_used: 2,
            ..Self::windows_client()
        }
    }

    /// Return options aligned with the macOS desktop client SPC TLLV profile.
    pub fn macos_client(main: bool) -> Self {
        Self {
            security_level: if main {
                SECURITY_LEVEL_MAIN
            } else {
                SECURITY_LEVEL_BASELINE
            },
            security_level_kdl: 0,
            capabilities_low: if main {
                CAPABILITIES_MAIN
            } else {
                CAPABILITIES_BASELINE
            },
            capabilities_high: 0,
            protocol_version_used: 1,
            protocol_versions_supported: MACOS_PROTOCOL_VERSIONS_SUPPORTED.to_vec(),
            supported_key_formats: Some(MACOS_SUPPORTED_KEY_FORMATS.to_vec()),
            device_type: Some(DEVICE_TYPE_MAC),
            device_os_version: 0x001A_0703,
            device_class: 1,
            kext_deny_list_version: Some(0),
            streaming_indicator: None,
            windows_ext_flags: None,
            ..Default::default()
        }
    }

    /// Return macOS Main/4K options paired with optional SPC v3 video session-key fields.
    pub fn macos_v3_video(main: bool) -> Self {
        Self {
            protocol_version_used: 2,
            ..Self::macos_client(main)
        }
    }

    /// Return Baseline options matching legacy kotone defaults.
    pub fn baseline() -> Self {
        Self {
            security_level: SECURITY_LEVEL_BASELINE,
            capabilities_low: CAPABILITIES_BASELINE,
            protocol_version_used: 1,
            protocol_versions_supported: vec![1],
            supported_key_formats: None,
            device_type: None,
            ..Default::default()
        }
    }

    /// Encode the 20-byte SecurityLevelReport (0xb18ee16ea50f6c02) TLLV value.
    pub fn encode_security_level_report(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(20);
        out.extend_from_slice(&1u32.to_be_bytes());
        out.extend_from_slice(&0u32.to_be_bytes());
        out.extend_from_slice(&self.security_level.to_be_bytes());
        out.extend_from_slice(&self.security_level_kdl.to_be_bytes());
        out
    }

    /// Encode the 16-byte Capabilities (0x9c02af3253c07fb2) TLLV value.
    pub fn encode_capabilities(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(16);
        out.extend_from_slice(&self.capabilities_high.to_be_bytes());
        out.extend_from_slice(&self.capabilities_low.to_be_bytes());
        out
    }

    /// Encode the 4-byte ProtocolVersionUsed (0x5d81bcbcc7f61703) TLLV value.
    pub fn encode_protocol_version_used(&self) -> Result<Vec<u8>> {
        if self.protocol_version_used == 0 {
            return Err(KotoneError::InvalidInput(format!(
                "protocol_version_used must be positive (version={})",
                self.protocol_version_used
            )));
        }
        Ok(self.protocol_version_used.to_be_bytes().to_vec())
    }

    /// Encode the ProtocolVersionsSupported (0x67b8fb79ecce1a13) TLLV value.
    pub fn encode_protocol_versions_supported(&self) -> Result<Vec<u8>> {
        if self.protocol_versions_supported.is_empty() {
            return Err(KotoneError::InvalidInput(
                "protocol_versions_supported must not be empty".into(),
            ));
        }
        let mut out = Vec::with_capacity(self.protocol_versions_supported.len() * 4);
        for &v in &self.protocol_versions_supported {
            out.extend_from_slice(&v.to_be_bytes());
        }
        Ok(out)
    }

    /// Encode the SupportedKeyFormats (0x8d8e84fa6cc35eb7) TLLV value, or None if omitted.
    pub fn encode_supported_key_formats(&self) -> Option<Vec<u8>> {
        let formats = self.supported_key_formats.as_ref()?;
        if formats.is_empty() {
            return None;
        }
        let mut out = Vec::with_capacity(12 + formats.len() * 8);
        out.extend_from_slice(&1u32.to_be_bytes());
        out.extend_from_slice(&0u32.to_be_bytes());
        out.extend_from_slice(&(formats.len() as u32).to_be_bytes());
        for &tag in formats {
            out.extend_from_slice(&tag.to_be_bytes());
        }
        Some(out)
    }

    /// Encode the 16-byte DeviceInfo (0xd43fc6abc596aae7) TLLV value if configured.
    pub fn encode_device_info(&self) -> Option<Vec<u8>> {
        let dt = self.device_type?;
        let mut out = Vec::with_capacity(16);
        out.extend_from_slice(&dt.to_be_bytes());
        out.extend_from_slice(&self.device_os_version.to_be_bytes());
        out.extend_from_slice(&self.device_class.to_be_bytes());
        Some(out)
    }

    pub fn encode_kext_deny_list(&self) -> Option<Vec<u8>> {
        self.kext_deny_list_version.map(|v| v.to_be_bytes().to_vec())
    }

    pub fn encode_streaming_indicator(&self) -> Option<Vec<u8>> {
        self.streaming_indicator.map(|v| v.to_be_bytes().to_vec())
    }

    pub fn encode_windows_ext_flags(&self) -> Option<Vec<u8>> {
        self.windows_ext_flags.map(|v| v.to_be_bytes().to_vec())
    }

    pub fn encode_windows_ext_context_value(
        value_u64: u64,
        magic: u32,
        reserved: u32,
        trailing: &[u8],
    ) -> Vec<u8> {
        let mut out = Vec::with_capacity(20 + trailing.len());
        out.extend_from_slice(&magic.to_be_bytes());
        out.extend_from_slice(&reserved.to_be_bytes());
        out.extend_from_slice(&value_u64.to_be_bytes());
        out.extend_from_slice(&(trailing.len() as u32).to_be_bytes());
        out.extend_from_slice(trailing);
        out
    }

    pub fn encode_windows_ext_context(&self) -> Result<Option<Vec<u8>>> {
        match &self.windows_ext_context {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() {
                    return Err(KotoneError::InvalidInput(
                        "windows_ext_context must not be empty when configured".into(),
                    ));
                }
                Ok(Some(raw.clone()))
            }
        }
    }

    pub fn encode_ext_device_auth_value(body: &[u8], version: u32) -> Result<Vec<u8>> {
        encode_ext_device_auth_value(body, version)
    }

    pub fn encode_ext_device_auth(&self) -> Result<Option<Vec<u8>>> {
        match &self.ext_device_auth {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() {
                    return Err(KotoneError::InvalidInput(
                        "ext_device_auth must not be empty when configured".into(),
                    ));
                }
                Ok(Some(raw.clone()))
            }
        }
    }

    pub fn encode_device_identity(&self) -> Result<Option<Vec<u8>>> {
        match &self.device_identity {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() {
                    return Err(KotoneError::InvalidInput(
                        "device_identity must not be empty when configured".into(),
                    ));
                }
                Ok(Some(raw.clone()))
            }
        }
    }

    pub fn encode_macos_device_identity_value(
        platform_uuid: &[u8],
        version: u32,
        flags: u32,
        os_version: u32,
    ) -> Result<Vec<u8>> {
        encode_macos_device_identity_value(platform_uuid, version, flags, os_version)
    }

    pub fn encode_macos_device_identity_from_uuid(
        io_platform_uuid: &str,
        version: u32,
        flags: u32,
        os_version: u32,
    ) -> Result<Vec<u8>> {
        encode_macos_device_identity_from_uuid(io_platform_uuid, version, flags, os_version)
    }

    pub fn decode_macos_device_identity_value(raw: &[u8]) -> Result<DecodedMacosDeviceIdentity> {
        decode_macos_device_identity_value(raw)
    }

    pub fn encode_macos_platform_ext(&self) -> Result<Option<Vec<u8>>> {
        match &self.macos_platform_ext {
            None => Ok(None),
            Some(raw) => Ok(Some(
                require_len(raw, MACOS_PLATFORM_EXT_LEN, "macos_platform_ext")?.to_vec(),
            )),
        }
    }

    pub fn encode_apple_silicon_attestation(&self) -> Result<Option<Vec<u8>>> {
        match &self.apple_silicon_attestation {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() {
                    return Err(KotoneError::InvalidInput(
                        "apple_silicon_attestation must not be empty when configured".into(),
                    ));
                }
                Ok(Some(raw.clone()))
            }
        }
    }

    pub fn encode_apple_silicon_chip_id(&self) -> Result<Option<Vec<u8>>> {
        match &self.apple_silicon_chip_id {
            None => Ok(None),
            Some(raw) => Ok(Some(
                require_len(raw, APPLE_SILICON_CHIP_ID_LEN, "apple_silicon_chip_id")?.to_vec(),
            )),
        }
    }

    pub fn encode_r2_v3(&self) -> Result<Option<Vec<u8>>> {
        match &self.r2_v3 {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() || raw.len() > R2_V3_MAX_LEN {
                    return Err(KotoneError::InvalidInput(format!(
                        "r2_v3 length must be between 1 and 64 bytes (length={})",
                        raw.len()
                    )));
                }
                Ok(Some(raw.clone()))
            }
        }
    }

    pub fn encode_sk_r1_v3(&self) -> Result<Option<Vec<u8>>> {
        match &self.sk_r1_v3 {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() || raw.len() > SKR1_V3_MAX_LEN {
                    return Err(KotoneError::InvalidInput(format!(
                        "sk_r1_v3 length must be between 1 and 256 bytes (length={})",
                        raw.len()
                    )));
                }
                Ok(Some(raw.clone()))
            }
        }
    }

    pub fn to_overrides(&self) -> Result<BTreeMap<u64, Vec<u8>>> {
        let mut overrides = BTreeMap::new();
        overrides.insert(TAG_SECURITY_LEVEL_REPORT, self.encode_security_level_report());
        overrides.insert(TAG_CLIENT_CAPABILITIES, self.encode_capabilities());
        overrides.insert(TAG_PROTOCOL_VERSION_USED, self.encode_protocol_version_used()?);
        overrides.insert(
            TAG_PROTOCOL_VERSIONS_SUPPORTED,
            self.encode_protocol_versions_supported()?,
        );
        if let Some(dev_info) = self.encode_device_info() {
            overrides.insert(TAG_DEVICE_INFO, dev_info);
        }
        if let Some(streaming) = self.encode_streaming_indicator() {
            overrides.insert(TAG_STREAMING_INDICATOR, streaming);
        }
        if let Some(ext_auth) = self.encode_ext_device_auth()? {
            overrides.insert(TAG_EXT_DEVICE_AUTH_BLOCK, ext_auth);
        }
        Ok(overrides)
    }

    pub fn to_insertions(&self) -> Result<HashMap<u64, Vec<(u64, Vec<u8>)>>> {
        let mut insertions: HashMap<u64, Vec<(u64, Vec<u8>)>> = HashMap::new();
        if let Some(skf) = self.encode_supported_key_formats() {
            insertions
                .entry(TAG_SECURITY_LEVEL_REPORT)
                .or_default()
                .push((TAG_SUPPORTED_KEY_FORMATS, skf));
        }
        if let Some(ext_ctx) = self.encode_windows_ext_context()? {
            insertions
                .entry(TAG_OFFLINE_SYNC)
                .or_default()
                .push((TAG_WINDOWS_EXT_CONTEXT, ext_ctx));
        }
        if let Some(dev_id) = self.encode_device_identity()? {
            insertions
                .entry(TAG_DEVICE_INFO)
                .or_default()
                .push((TAG_DEVICE_IDENTITY, dev_id));
        }
        if let Some(kdl) = self.encode_kext_deny_list() {
            insertions
                .entry(TAG_DEVICE_INFO)
                .or_default()
                .push((TAG_KEXT_DENY_LIST, kdl));
        }
        if let Some(ext_flags) = self.encode_windows_ext_flags() {
            insertions
                .entry(TAG_DEVICE_INFO)
                .or_default()
                .push((TAG_WINDOWS_EXT_FLAGS, ext_flags));
        }
        if let Some(mac_ext) = self.encode_macos_platform_ext()? {
            insertions
                .entry(TAG_DEVICE_INFO)
                .or_default()
                .push((TAG_MACOS_PLATFORM_EXT, mac_ext));
        }
        if let Some(as_attest) = self.encode_apple_silicon_attestation()? {
            insertions
                .entry(TAG_DEVICE_INFO)
                .or_default()
                .push((TAG_APPLE_SILICON_ATTESTATION, as_attest));
        }
        if let Some(as_chip) = self.encode_apple_silicon_chip_id()? {
            insertions
                .entry(TAG_DEVICE_INFO)
                .or_default()
                .push((TAG_APPLE_SILICON_CHIP_ID, as_chip));
        }
        if let Some(r2_v3) = self.encode_r2_v3()? {
            insertions
                .entry(TAG_R2)
                .or_default()
                .push((TAG_R2_V3, r2_v3));
        }
        if let Some(sk_r1_v3) = self.encode_sk_r1_v3()? {
            insertions
                .entry(TAG_R2)
                .or_default()
                .push((TAG_SKR1_V3, sk_r1_v3));
        }
        Ok(insertions)
    }

    pub fn describe(&self) -> SpcTllvOptionsDescription {
        let caps = ((self.capabilities_high as u128) << 64) | (self.capabilities_low as u128);
        SpcTllvOptionsDescription {
            security_level: format!("0x{:x}", self.security_level),
            capabilities: format!("0x{caps:x}"),
            protocol_version_used: self.protocol_version_used,
            protocol_versions_supported: self.protocol_versions_supported.clone(),
            supported_key_formats: self.supported_key_formats.as_ref().and_then(|v| {
                if v.is_empty() {
                    None
                } else {
                    Some(v.iter().map(|t| format!("0x{t:x}")).collect())
                }
            }),
            device_type: self.device_type.map(|dt| format!("0x{dt:x}")),
            device_os_version: self
                .device_type
                .map(|_| format!("0x{:x}", self.device_os_version)),
            device_class: self.device_type.map(|_| self.device_class),
            kext_deny_list_version: self.kext_deny_list_version,
            streaming_indicator: self.streaming_indicator.map(|s| format!("0x{s:x}")),
            windows_ext_flags: self.windows_ext_flags.map(|f| format!("0x{f:x}")),
            windows_ext_context_len: self.windows_ext_context.as_ref().map(|v| v.len()),
            ext_device_auth_len: self.ext_device_auth.as_ref().map(|v| v.len()),
            device_identity_len: self.device_identity.as_ref().map(|v| v.len()),
            r2_v3_len: self.r2_v3.as_ref().map(|v| v.len()),
            sk_r1_v3_len: self.sk_r1_v3.as_ref().map(|v| v.len()),
            macos_platform_ext_len: self.macos_platform_ext.as_ref().map(|v| v.len()),
            apple_silicon_attestation_len: self.apple_silicon_attestation.as_ref().map(|v| v.len()),
            apple_silicon_chip_id_len: self.apple_silicon_chip_id.as_ref().map(|v| v.len()),
        }
    }
}

/// Rewrite a plaintext TLLV stream by applying `options` overrides and insertions.
pub fn transform_tllv_stream(
    plaintext_tllv: &[u8],
    options: &SpcTllvOptions,
    seed: Option<u64>,
) -> Result<Vec<u8>> {
    let blocks = parse_tllv_stream(plaintext_tllv)?;
    let mut seeded;
    let mut os_rng = OsRng;
    let rng: &mut dyn RngLike = match seed {
        Some(s) => {
            seeded = SeededRng::new(s ^ 0x1357_2468);
            &mut seeded
        }
        None => &mut os_rng,
    };

    let overrides = options.to_overrides()?;
    let insertions = options.to_insertions()?;

    let mut out = Vec::new();
    let mut seen = HashSet::new();

    for block in blocks {
        let tag = block.tag;
        seen.insert(tag);
        if let Some(ov) = overrides.get(&tag) {
            out.extend_from_slice(&pack_tllv_block(tag, ov, rng, block.total));
        } else {
            out.extend_from_slice(&tag.to_be_bytes());
            out.extend_from_slice(&(block.total as u32).to_be_bytes());
            out.extend_from_slice(&(block.vlen as u32).to_be_bytes());
            out.extend_from_slice(&block.value);
            out.extend_from_slice(&block.pad);
        }
        if let Some(ins_list) = insertions.get(&tag) {
            for (insert_tag, insert_value) in ins_list {
                if !seen.contains(insert_tag) {
                    out.extend_from_slice(&pack_tllv_block(*insert_tag, insert_value, rng, 0));
                    seen.insert(*insert_tag);
                }
            }
        }
    }

    for (&tag, value) in &overrides {
        if !seen.contains(&tag) {
            out.extend_from_slice(&pack_tllv_block(tag, value, rng, 0));
            seen.insert(tag);
        }
    }

    for entries in insertions.values() {
        for (insert_tag, insert_value) in entries {
            if !seen.contains(insert_tag) {
                out.extend_from_slice(&pack_tllv_block(*insert_tag, insert_value, rng, 0));
                seen.insert(*insert_tag);
            }
        }
    }

    Ok(out)
}
