//! ExtDeviceAuthBlock (88 B) and compact macOS DeviceIdentity (36 B) codecs.

use sha1::{Digest, Sha1};
use uuid::Uuid;

use crate::container::{
    aes128_cbc_decrypt_nopad, aes128_cbc_encrypt_nopad, select_leaf_cert, split_der_certs,
};
use crate::error::{KotoneError, Result};
use crate::fields::{IV_EXT, K_EXT};
use crate::tllv::os_rand_bytes;

pub const EXT_DEVICE_AUTH_VERSION: u32 = 2;
pub const EXT_DEVICE_AUTH_BODY_LEN: usize = 80;
pub const EXT_DEVICE_AUTH_TOTAL_LEN: usize = 88;
pub const EXT_DEVICE_AUTH_NONCE_LEN: usize = 16;
pub const EXT_DEVICE_AUTH_CERT_SHA1_LEN: usize = 20;
pub const EXT_DEVICE_AUTH_SESSION_MATERIAL_LEN: usize = 32;
pub const EXT_DEVICE_AUTH_FLAGS: u32 = 0x1408_0100;
pub const EXT_DEVICE_AUTH_TYPE: u32 = 4;
pub const EXT_DEVICE_AUTH_TYPE_MACOS: u32 = 2;
pub const EXT_DEVICE_AUTH_AES_KEY: [u8; 16] = K_EXT;
pub const EXT_DEVICE_AUTH_AES_IV: [u8; 16] = IV_EXT;

pub const MACOS_DEVICE_IDENTITY_LEN: usize = 36;

fn require_len<'a>(value: &'a [u8], size: usize, name: &str) -> Result<&'a [u8]> {
    if value.len() != size {
        return Err(KotoneError::InvalidInput(format!(
            "{name} must be {size} bytes, got {}",
            value.len()
        )));
    }
    Ok(value)
}

fn resolve_ext_device_auth_cert_sha1(
    cert_sha1: Option<&[u8]>,
    cert_der: Option<&[u8]>,
) -> Result<[u8; 20]> {
    if let Some(h) = cert_sha1 {
        let h = require_len(h, EXT_DEVICE_AUTH_CERT_SHA1_LEN, "cert_sha1")?;
        return Ok(h.try_into().unwrap());
    }
    let raw_cert = cert_der.ok_or_else(|| {
        KotoneError::InvalidInput("either cert_sha1 or cert_der is required for ExtDeviceAuthBlock".into())
    })?;
    if raw_cert.is_empty() {
        return Err(KotoneError::InvalidInput("cert_der must not be empty".into()));
    }
    match select_leaf_cert(raw_cert) {
        Ok(leaf) => Ok(leaf.sha1),
        Err(_) => {
            let certs = split_der_certs(raw_cert)?;
            Ok(Sha1::digest(&certs[0].1).into())
        }
    }
}

/// Encode an ExtDeviceAuthBlock (0x82c2a59e989cd817) 8-byte header + body payload.
pub fn encode_ext_device_auth_value(body: &[u8], version: u32) -> Result<Vec<u8>> {
    if body.is_empty() {
        return Err(KotoneError::InvalidInput(
            "ext_device_auth body must not be empty".into(),
        ));
    }
    let mut out = Vec::with_capacity(8 + body.len());
    out.extend_from_slice(&version.to_be_bytes());
    out.extend_from_slice(&(body.len() as u32).to_be_bytes());
    out.extend_from_slice(body);
    Ok(out)
}

/// Assemble the 80-byte plaintext body for an ExtDeviceAuthBlock.
pub fn encode_ext_device_auth_plaintext(
    cert_sha1: Option<&[u8]>,
    cert_der: Option<&[u8]>,
    nonce: Option<&[u8]>,
    session_material: Option<&[u8]>,
    flags: u32,
    auth_type: u32,
) -> Result<Vec<u8>> {
    let nonce_bytes = match nonce {
        Some(n) => require_len(n, EXT_DEVICE_AUTH_NONCE_LEN, "nonce")?.to_vec(),
        None => os_rand_bytes(EXT_DEVICE_AUTH_NONCE_LEN)?,
    };
    let cert_digest = resolve_ext_device_auth_cert_sha1(cert_sha1, cert_der)?;
    let material_bytes = match session_material {
        Some(m) => require_len(m, EXT_DEVICE_AUTH_SESSION_MATERIAL_LEN, "session_material")?.to_vec(),
        None => os_rand_bytes(EXT_DEVICE_AUTH_SESSION_MATERIAL_LEN)?,
    };

    let mut out = Vec::with_capacity(80);
    out.extend_from_slice(&nonce_bytes);
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(&auth_type.to_be_bytes());
    out.extend_from_slice(&cert_digest);
    out.extend_from_slice(&(material_bytes.len() as u32).to_be_bytes());
    out.extend_from_slice(&material_bytes);
    Ok(out)
}

/// Parameters for [`encode_ext_device_auth_block`].
#[derive(Debug, Clone)]
pub struct ExtDeviceAuthBlockParams<'a> {
    pub cert_sha1: Option<&'a [u8]>,
    pub cert_der: Option<&'a [u8]>,
    pub nonce: Option<&'a [u8]>,
    pub session_material: Option<&'a [u8]>,
    pub plaintext_body: Option<&'a [u8]>,
    pub flags: u32,
    pub auth_type: u32,
    pub version: u32,
}

impl Default for ExtDeviceAuthBlockParams<'_> {
    fn default() -> Self {
        Self {
            cert_sha1: None,
            cert_der: None,
            nonce: None,
            session_material: None,
            plaintext_body: None,
            flags: EXT_DEVICE_AUTH_FLAGS,
            auth_type: EXT_DEVICE_AUTH_TYPE,
            version: EXT_DEVICE_AUTH_VERSION,
        }
    }
}

/// Encode an 88-byte ExtDeviceAuthBlock (8-byte header + AES-128-CBC encrypted 80-byte body).
pub fn encode_ext_device_auth_block(params: ExtDeviceAuthBlockParams<'_>) -> Result<Vec<u8>> {
    let body_plain = match params.plaintext_body {
        Some(pb) => require_len(pb, EXT_DEVICE_AUTH_BODY_LEN, "plaintext_body")?.to_vec(),
        None => encode_ext_device_auth_plaintext(
            params.cert_sha1,
            params.cert_der,
            params.nonce,
            params.session_material,
            params.flags,
            params.auth_type,
        )?,
    };
    let encrypted_body = aes128_cbc_encrypt_nopad(&EXT_DEVICE_AUTH_AES_KEY, &EXT_DEVICE_AUTH_AES_IV, &body_plain)?;
    encode_ext_device_auth_value(&encrypted_body, params.version)
}

#[derive(Debug, Clone)]
pub struct DecodedExtDeviceAuthBlock {
    pub version: u32,
    pub body_len: u32,
    pub nonce: [u8; 16],
    pub flags: u32,
    pub auth_type: u32,
    pub cert_sha1: [u8; 20],
    pub session_material_len: u32,
    pub session_material: [u8; 32],
    pub plaintext_body: [u8; 80],
}

/// Decode and decrypt an 88-byte ExtDeviceAuthBlock into its structured fields.
pub fn decode_ext_device_auth_block(raw: &[u8]) -> Result<DecodedExtDeviceAuthBlock> {
    if raw.len() != EXT_DEVICE_AUTH_TOTAL_LEN {
        return Err(KotoneError::InvalidInput(format!(
            "ExtDeviceAuthBlock must be 88 bytes, got {}",
            raw.len()
        )));
    }
    let version = u32::from_be_bytes(raw[0..4].try_into().unwrap());
    let body_len = u32::from_be_bytes(raw[4..8].try_into().unwrap());
    if body_len as usize != EXT_DEVICE_AUTH_BODY_LEN {
        return Err(KotoneError::InvalidInput(format!(
            "ExtDeviceAuthBlock body length must be 80 bytes, got {body_len}"
        )));
    }
    let body_plain = aes128_cbc_decrypt_nopad(&EXT_DEVICE_AUTH_AES_KEY, &EXT_DEVICE_AUTH_AES_IV, &raw[8..])?;
    Ok(DecodedExtDeviceAuthBlock {
        version,
        body_len,
        nonce: body_plain[0..16].try_into().unwrap(),
        flags: u32::from_be_bytes(body_plain[16..20].try_into().unwrap()),
        auth_type: u32::from_be_bytes(body_plain[20..24].try_into().unwrap()),
        cert_sha1: body_plain[24..44].try_into().unwrap(),
        session_material_len: u32::from_be_bytes(body_plain[44..48].try_into().unwrap()),
        session_material: body_plain[48..80].try_into().unwrap(),
        plaintext_body: body_plain.try_into().unwrap(),
    })
}

/// Encode the 36-byte compact macOS DeviceIdentity (0x94c17cd676c69b59) TLLV value.
pub fn encode_macos_device_identity_value(
    platform_uuid: &[u8],
    version: u32,
    flags: u32,
    os_version: u32,
) -> Result<Vec<u8>> {
    let uuid_bytes = require_len(platform_uuid, 16, "platform_uuid")?;
    let mut out = Vec::with_capacity(MACOS_DEVICE_IDENTITY_LEN);
    out.extend_from_slice(&version.to_be_bytes());
    out.extend_from_slice(&flags.to_be_bytes());
    out.extend_from_slice(uuid_bytes);
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&0u32.to_be_bytes());
    out.extend_from_slice(&os_version.to_be_bytes());
    Ok(out)
}

/// Parse a canonical IOPlatformUUID string and encode the 36-byte macOS DeviceIdentity value.
pub fn encode_macos_device_identity_from_uuid(
    io_platform_uuid: &str,
    version: u32,
    flags: u32,
    os_version: u32,
) -> Result<Vec<u8>> {
    let parsed = Uuid::parse_str(io_platform_uuid.trim())
        .map_err(|_| KotoneError::InvalidInput("io_platform_uuid must be a valid UUID string".into()))?;
    encode_macos_device_identity_value(parsed.as_bytes(), version, flags, os_version)
}

#[derive(Debug, Clone)]
pub struct DecodedMacosDeviceIdentity {
    pub version: u32,
    pub flags: u32,
    pub platform_uuid: [u8; 16],
    pub platform_uuid_str: String,
    pub reserved: (u32, u32),
    pub os_version: u32,
}

/// Decode a 36-byte compact macOS DeviceIdentity (0x94c17cd676c69b59) TLLV value.
pub fn decode_macos_device_identity_value(raw: &[u8]) -> Result<DecodedMacosDeviceIdentity> {
    let data = require_len(raw, MACOS_DEVICE_IDENTITY_LEN, "device_identity")?;
    let version = u32::from_be_bytes(data[0..4].try_into().unwrap());
    let flags = u32::from_be_bytes(data[4..8].try_into().unwrap());
    let platform_uuid: [u8; 16] = data[8..24].try_into().unwrap();
    let r0 = u32::from_be_bytes(data[24..28].try_into().unwrap());
    let r1 = u32::from_be_bytes(data[28..32].try_into().unwrap());
    let os_version = u32::from_be_bytes(data[32..36].try_into().unwrap());
    let platform_uuid_str = Uuid::from_bytes(platform_uuid)
        .hyphenated()
        .encode_upper(&mut Uuid::encode_buffer())
        .to_string();
    Ok(DecodedMacosDeviceIdentity {
        version,
        flags,
        platform_uuid,
        platform_uuid_str,
        reserved: (r0, r1),
        os_version,
    })
}
