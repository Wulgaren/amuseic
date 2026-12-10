//! SPC v2 and v3 container builder and parser.

use std::collections::BTreeMap;

use aes::cipher::{BlockDecrypt, BlockEncrypt, KeyInit};
use aes::Aes128;
use cbc::cipher::{block_padding::NoPadding, BlockDecryptMut, BlockEncryptMut, KeyIvInit};
use cmac::{Cmac, Mac};
use rsa::pkcs8::DecodePublicKey;
use rsa::traits::PublicKeyParts;
use rsa::{Oaep, RsaPrivateKey, RsaPublicKey};
use sha1::Sha1;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use x509_parser::prelude::*;

use crate::error::{KotoneError, Result};
use crate::tllv::os_rand_bytes;

pub const SPC_V2_VERSION: u32 = 2;
pub const SPC_V2_RESERVED: u32 = 0;
pub const SPC_V2_HEADER_LEN: usize = 304;

pub const SPC_V3_VERSION: u32 = 3;
pub const SPC_V3_RESERVED: u32 = 0;
pub const SPC_V3_HEADER_LEN: usize = 328;
pub const SPC_V3_INTEGRITY_TAG_LEN: usize = 16;
pub const SPC_V3_MIN_LEN: usize = SPC_V3_HEADER_LEN + SPC_V3_INTEGRITY_TAG_LEN;
pub const SPC_V3_WRAPPED_KEY_LEN: usize = 256;
pub const SPC_V3_CERT_HASH_LEN: usize = 32;

pub const SPC_V3_PROTOCOL_VERSION_UUID: [u8; 16] = [
    0x66, 0x44, 0xff, 0x2b, 0xa8, 0x7c, 0x99, 0xb6, 0xff, 0x96, 0x55, 0x27, 0x0c, 0xd0, 0x68, 0xa6,
];
pub const SPC_V3_ENCRYPTION_KEY_SEED: [u8; 16] = [
    0x70, 0xd1, 0xe6, 0xc3, 0x4f, 0x07, 0xe8, 0x49, 0xb3, 0xa6, 0x24, 0x34, 0x0f, 0x4f, 0x17, 0x6d,
];
pub const SPC_V3_INTEGRITY_KEY_SEED: [u8; 16] = [
    0x96, 0xd3, 0x43, 0x5f, 0x6e, 0xf0, 0x8d, 0x7d, 0x12, 0x1f, 0xa8, 0x6b, 0x25, 0x3e, 0x4a, 0xc9,
];
pub const SPC_V3_ENCRYPTION_IV_SEED: [u8; 16] = [
    0xc1, 0x1b, 0x3e, 0xd1, 0xa3, 0x80, 0x3f, 0x4e, 0x13, 0x22, 0xa0, 0x88, 0x03, 0x14, 0x5a, 0xc6,
];

pub const OFF_VERSION: usize = 0x00;
pub const OFF_RESERVED: usize = 0x04;
pub const OFF_DATA_IV: usize = 0x08;
pub const OFF_WRAPPED_KEY: usize = 0x18;
pub const OFF_CERT_HASH: usize = 0x118;
pub const OFF_PAYLOAD_LEN: usize = 0x12C;
pub const OFF_PAYLOAD: usize = 0x130;

pub const LEN_DATA_IV: usize = 16;
pub const LEN_SPCK: usize = 16;
pub const LEN_WRAPPED_KEY: usize = 256;
pub const LEN_CERT_HASH: usize = 20;

/// Minimal CSPRNG adapter backed by `getrandom` for `rsa` 0.9 (`rand_core` 0.6).
struct GetRandomRng;

impl rsa::rand_core::RngCore for GetRandomRng {
    fn next_u32(&mut self) -> u32 {
        let mut buf = [0u8; 4];
        self.fill_bytes(&mut buf);
        u32::from_le_bytes(buf)
    }

    fn next_u64(&mut self) -> u64 {
        let mut buf = [0u8; 8];
        self.fill_bytes(&mut buf);
        u64::from_le_bytes(buf)
    }

    fn fill_bytes(&mut self, dest: &mut [u8]) {
        getrandom::getrandom(dest).expect("getrandom failed");
    }

    fn try_fill_bytes(&mut self, dest: &mut [u8]) -> std::result::Result<(), rsa::rand_core::Error> {
        getrandom::getrandom(dest)
            .map_err(|e| rsa::rand_core::Error::from(std::num::NonZeroU32::new(e.code().get()).unwrap()))
    }
}

impl rsa::rand_core::CryptoRng for GetRandomRng {}

/// Selected RSA-2048 leaf certificate metadata.
#[derive(Debug, Clone)]
pub struct LeafCertInfo {
    pub index: usize,
    pub offset: usize,
    pub length: usize,
    pub der: Vec<u8>,
    pub sha1: [u8; 20],
    pub public_key: RsaPublicKey,
    pub key_size: usize,
    pub subject: String,
}

/// Split one or more concatenated X.509 DER certificates into `(offset, der_bytes)`.
pub fn split_der_certs(cert_bundle: &[u8]) -> Result<Vec<(usize, Vec<u8>)>> {
    if cert_bundle.is_empty() {
        return Err(KotoneError::InvalidInput("Empty certificate buffer".into()));
    }
    let mut out = Vec::new();
    let mut off = 0usize;
    let total_len = cert_bundle.len();
    while off < total_len {
        if off + 2 > total_len || cert_bundle[off] != 0x30 {
            return Err(KotoneError::InvalidInput(format!(
                "Expected ASN.1 SEQUENCE (0x30) at offset {off}"
            )));
        }
        let len_byte = cert_bundle[off + 1];
        let elem_len = if (len_byte & 0x80) != 0 {
            let num_octets = (len_byte & 0x7F) as usize;
            if num_octets == 0 || num_octets > 8 || off + 2 + num_octets > total_len {
                return Err(KotoneError::InvalidInput(format!(
                    "Invalid DER indefinite/truncated length at offset {off}"
                )));
            }
            let mut body_len = 0usize;
            for &b in &cert_bundle[off + 2..off + 2 + num_octets] {
                body_len = (body_len << 8) | (b as usize);
            }
            2 + num_octets + body_len
        } else {
            2 + (len_byte as usize)
        };
        if off + elem_len > total_len {
            return Err(KotoneError::InvalidInput(format!(
                "DER certificate at offset {off} extends beyond buffer ({} > {total_len})",
                off + elem_len
            )));
        }
        out.push((off, cert_bundle[off..off + elem_len].to_vec()));
        off += elem_len;
    }
    Ok(out)
}

/// Select the RSA-2048 leaf certificate from a single DER or concatenated DER bundle.
pub fn select_leaf_cert(cert_bundle: &[u8]) -> Result<LeafCertInfo> {
    let entries = split_der_certs(cert_bundle)?;
    let mut parsed_summary = Vec::new();
    let mut last_rsa2048: Option<LeafCertInfo> = None;

    for (idx, (off, raw)) in entries.into_iter().enumerate() {
        let (_, cert) = X509Certificate::from_der(&raw).map_err(|e| {
            KotoneError::InvalidInput(format!("Failed to parse X.509 DER at index {idx}: {e}"))
        })?;
        let subject = cert.subject().to_string();
        if let Ok(pub_key) = RsaPublicKey::from_public_key_der(cert.public_key().raw) {
            let key_size = pub_key.size() * 8;
            parsed_summary.push((idx, Some(key_size), subject.clone()));
            if key_size == 2048 {
                let sha1: [u8; 20] = Sha1::digest(&raw).into();
                last_rsa2048 = Some(LeafCertInfo {
                    index: idx,
                    offset: off,
                    length: raw.len(),
                    der: raw,
                    sha1,
                    public_key: pub_key,
                    key_size,
                    subject,
                });
            }
        } else {
            parsed_summary.push((idx, None, subject));
        }
    }

    last_rsa2048.ok_or_else(|| {
        KotoneError::InvalidInput(format!(
            "No RSA-2048 leaf certificate found in bundle: {parsed_summary:?}"
        ))
    })
}

/// Return the 20-byte SHA-1 hash of the selected RSA-2048 leaf certificate.
pub fn cert_sha1(cert_der: &[u8]) -> Result<[u8; 20]> {
    Ok(select_leaf_cert(cert_der)?.sha1)
}

/// Encrypt bytes with RSA-2048-OAEP (SHA-256 hash, MGF1-SHA256, empty label).
pub fn rsa_oaep_sha256_encrypt(public_key: &RsaPublicKey, plaintext: &[u8]) -> Result<Vec<u8>> {
    if public_key.size() * 8 != 2048 {
        return Err(KotoneError::InvalidInput(
            "RSA-2048 public key is required for SPC v2".into(),
        ));
    }
    let padding = Oaep::new::<Sha256>();
    let mut rng = GetRandomRng;
    let wrapped = public_key
        .encrypt(&mut rng, padding, plaintext)
        .map_err(|e| KotoneError::Crypto(format!("RSA-OAEP encrypt failed: {e}")))?;
    if wrapped.len() != LEN_WRAPPED_KEY {
        return Err(KotoneError::Crypto(format!(
            "Unexpected wrapped key length {} != {LEN_WRAPPED_KEY}",
            wrapped.len()
        )));
    }
    Ok(wrapped)
}

/// Decrypt RSA-2048-OAEP-SHA256 wrapped key block.
pub fn rsa_oaep_sha256_decrypt(private_key: &RsaPrivateKey, ciphertext: &[u8]) -> Result<Vec<u8>> {
    if ciphertext.len() != LEN_WRAPPED_KEY {
        return Err(KotoneError::InvalidInput(format!(
            "Expected {LEN_WRAPPED_KEY}-byte wrapped key, got {}",
            ciphertext.len()
        )));
    }
    let padding = Oaep::new::<Sha256>();
    private_key
        .decrypt(padding, ciphertext)
        .map_err(|e| KotoneError::Crypto(format!("RSA-OAEP decrypt failed: {e}")))
}

/// Encrypt 16-byte aligned plaintext using raw AES-128-CBC (no extra padding).
pub fn aes128_cbc_encrypt_nopad(key: &[u8], iv: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    if key.len() != LEN_SPCK {
        return Err(KotoneError::InvalidInput(format!(
            "AES-128 key must be {LEN_SPCK} bytes, got {}",
            key.len()
        )));
    }
    if iv.len() != LEN_DATA_IV {
        return Err(KotoneError::InvalidInput(format!(
            "AES-128-CBC IV must be {LEN_DATA_IV} bytes, got {}",
            iv.len()
        )));
    }
    if plaintext.is_empty() || plaintext.len() % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "Plaintext TLLV length must be a positive multiple of 16, got {}",
            plaintext.len()
        )));
    }
    let enc = cbc::Encryptor::<Aes128>::new_from_slices(key, iv)
        .map_err(|e| KotoneError::Crypto(format!("AES-128-CBC init failed: {e}")))?;
    let mut buf = plaintext.to_vec();
    let len = buf.len();
    enc.encrypt_padded_mut::<NoPadding>(&mut buf, len)
        .map_err(|e| KotoneError::Crypto(format!("AES-128-CBC encrypt failed: {e}")))?;
    Ok(buf)
}

/// Decrypt 16-byte aligned ciphertext using raw AES-128-CBC (no padding strip).
pub fn aes128_cbc_decrypt_nopad(key: &[u8], iv: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
    if key.len() != LEN_SPCK {
        return Err(KotoneError::InvalidInput(format!(
            "AES-128 key must be {LEN_SPCK} bytes, got {}",
            key.len()
        )));
    }
    if iv.len() != LEN_DATA_IV {
        return Err(KotoneError::InvalidInput(format!(
            "AES-128-CBC IV must be {LEN_DATA_IV} bytes, got {}",
            iv.len()
        )));
    }
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "Encrypted payload length must be a positive multiple of 16, got {}",
            ciphertext.len()
        )));
    }
    let dec = cbc::Decryptor::<Aes128>::new_from_slices(key, iv)
        .map_err(|e| KotoneError::Crypto(format!("AES-128-CBC init failed: {e}")))?;
    let mut buf = ciphertext.to_vec();
    dec.decrypt_padded_mut::<NoPadding>(&mut buf)
        .map_err(|e| KotoneError::Crypto(format!("AES-128-CBC decrypt failed: {e}")))?;
    Ok(buf)
}

/// AES-128-ECB encrypt without padding; plaintext length must be a positive multiple of 16.
pub fn aes128_ecb_encrypt(key: &[u8], plaintext: &[u8]) -> Result<Vec<u8>> {
    if key.len() != 16 {
        return Err(KotoneError::InvalidInput(format!(
            "AES-128 key must be 16 bytes, got {}",
            key.len()
        )));
    }
    if plaintext.is_empty() || plaintext.len() % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "ECB plaintext length must be a positive multiple of 16, got {}",
            plaintext.len()
        )));
    }
    let cipher = Aes128::new_from_slice(key)
        .map_err(|e| KotoneError::Crypto(format!("AES-128 init failed: {e}")))?;
    let mut out = plaintext.to_vec();
    for chunk in out.chunks_exact_mut(16) {
        cipher.encrypt_block(chunk.into());
    }
    Ok(out)
}

/// AES-128-ECB decrypt without padding; ciphertext length must be a positive multiple of 16.
pub fn aes128_ecb_decrypt(key: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>> {
    if key.len() != 16 {
        return Err(KotoneError::InvalidInput(format!(
            "AES-128 key must be 16 bytes, got {}",
            key.len()
        )));
    }
    if ciphertext.is_empty() || ciphertext.len() % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "ECB ciphertext length must be a positive multiple of 16, got {}",
            ciphertext.len()
        )));
    }
    let cipher = Aes128::new_from_slice(key)
        .map_err(|e| KotoneError::Crypto(format!("AES-128 init failed: {e}")))?;
    let mut out = ciphertext.to_vec();
    for chunk in out.chunks_exact_mut(16) {
        cipher.decrypt_block(chunk.into());
    }
    Ok(out)
}

/// Assemble a complete SPC v2 binary message from plaintext TLLV bytes.
pub fn build_spc(
    tllv_bytes: &[u8],
    cert_der: &[u8],
    spck: Option<&[u8]>,
    data_iv: Option<&[u8]>,
) -> Result<Vec<u8>> {
    if tllv_bytes.is_empty() || tllv_bytes.len() % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "tllv_bytes length must be a positive multiple of 16, got {}",
            tllv_bytes.len()
        )));
    }
    let key = match spck {
        Some(k) => {
            if k.len() != LEN_SPCK {
                return Err(KotoneError::InvalidInput(format!(
                    "spck must be {LEN_SPCK} bytes, got {}",
                    k.len()
                )));
            }
            k.to_vec()
        }
        None => os_rand_bytes(LEN_SPCK)?,
    };
    let iv = match data_iv {
        Some(v) => {
            if v.len() != LEN_DATA_IV {
                return Err(KotoneError::InvalidInput(format!(
                    "data_iv must be {LEN_DATA_IV} bytes, got {}",
                    v.len()
                )));
            }
            v.to_vec()
        }
        None => os_rand_bytes(LEN_DATA_IV)?,
    };

    let leaf = select_leaf_cert(cert_der)?;
    let wrapped_key = rsa_oaep_sha256_encrypt(&leaf.public_key, &key)?;
    let payload = aes128_cbc_encrypt_nopad(&key, &iv, tllv_bytes)?;

    let mut out = Vec::with_capacity(SPC_V2_HEADER_LEN + payload.len());
    out.extend_from_slice(&SPC_V2_VERSION.to_be_bytes());
    out.extend_from_slice(&SPC_V2_RESERVED.to_be_bytes());
    out.extend_from_slice(&iv);
    out.extend_from_slice(&wrapped_key);
    out.extend_from_slice(&leaf.sha1);
    out.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    out.extend_from_slice(&payload);
    Ok(out)
}

#[derive(Debug, Clone)]
pub struct ParsedSpcV2 {
    pub total_len: usize,
    pub header_len: usize,
    pub version: u32,
    pub reserved: u32,
    pub data_iv: [u8; 16],
    pub data_iv_hex: String,
    pub wrapped_key: Vec<u8>,
    pub wrapped_key_hex: String,
    pub cert_hash: [u8; 20],
    pub cert_hash_hex: String,
    pub payload_len: usize,
    pub payload: Vec<u8>,
    pub unwrapped_spck: Option<Vec<u8>>,
    pub plaintext_tllv: Option<Vec<u8>>,
    pub checks: BTreeMap<String, bool>,
    pub valid: bool,
}

/// Parse an SPC v2 binary message and validate structural invariants.
pub fn parse_spc(
    data: &[u8],
    expected_cert_der: Option<&[u8]>,
    expected_cert_hash: Option<&[u8]>,
    spck: Option<&[u8]>,
    private_key: Option<&RsaPrivateKey>,
) -> Result<ParsedSpcV2> {
    let total_len = data.len();
    if total_len < SPC_V2_HEADER_LEN {
        return Err(KotoneError::InvalidInput(format!(
            "SPC buffer too short: {total_len} < {SPC_V2_HEADER_LEN}"
        )));
    }
    let version = u32::from_be_bytes(data[OFF_VERSION..OFF_RESERVED].try_into().unwrap());
    let reserved = u32::from_be_bytes(data[OFF_RESERVED..OFF_DATA_IV].try_into().unwrap());
    let data_iv: [u8; 16] = data[OFF_DATA_IV..OFF_WRAPPED_KEY].try_into().unwrap();
    let wrapped_key = data[OFF_WRAPPED_KEY..OFF_CERT_HASH].to_vec();
    let cert_hash: [u8; 20] = data[OFF_CERT_HASH..OFF_PAYLOAD_LEN].try_into().unwrap();
    let payload_len = u32::from_be_bytes(data[OFF_PAYLOAD_LEN..OFF_PAYLOAD].try_into().unwrap()) as usize;
    let payload = data[OFF_PAYLOAD..].to_vec();

    let exp_hash: Option<[u8; 20]> = if let Some(h) = expected_cert_hash {
        if h.len() != 20 {
            return Err(KotoneError::InvalidInput(format!(
                "expected_cert_hash must be 20 bytes, got {}",
                h.len()
            )));
        }
        Some(h.try_into().unwrap())
    } else if let Some(der) = expected_cert_der {
        Some(cert_sha1(der)?)
    } else {
        None
    };

    let mut checks = BTreeMap::new();
    checks.insert("version_eq_2".into(), version == SPC_V2_VERSION);
    checks.insert("reserved_eq_0".into(), reserved == SPC_V2_RESERVED);
    checks.insert("wrapped_len_256".into(), wrapped_key.len() == LEN_WRAPPED_KEY);
    checks.insert("cert_hash_len_20".into(), cert_hash.len() == LEN_CERT_HASH);
    checks.insert("payload_non_empty".into(), payload_len > 0);
    checks.insert("payload_len_mod16".into(), payload_len % 16 == 0);
    checks.insert(
        "size_conservation".into(),
        SPC_V2_HEADER_LEN + payload_len == total_len,
    );
    if let Some(eh) = exp_hash {
        checks.insert("cert_hash_match".into(), cert_hash == eh);
    }

    let mut unwrapped_spck: Option<Vec<u8>> = None;
    if let Some(pk) = private_key {
        let unwrapped = rsa_oaep_sha256_decrypt(pk, &wrapped_key)?;
        checks.insert("oaep_unwrap_len_16".into(), unwrapped.len() == LEN_SPCK);
        if let Some(k) = spck {
            checks.insert("oaep_spck_match".into(), unwrapped.as_slice() == k);
        }
        unwrapped_spck = Some(unwrapped);
    }

    let decrypt_key = unwrapped_spck.as_deref().or(spck);
    let plaintext_tllv = if let Some(dk) = decrypt_key {
        if checks["size_conservation"] && checks["payload_len_mod16"] && checks["payload_non_empty"]
        {
            Some(aes128_cbc_decrypt_nopad(dk, &data_iv, &payload)?)
        } else {
            None
        }
    } else {
        None
    };

    let valid = checks.values().all(|&v| v);
    Ok(ParsedSpcV2 {
        total_len,
        header_len: SPC_V2_HEADER_LEN,
        version,
        reserved,
        data_iv,
        data_iv_hex: hex::encode(data_iv),
        wrapped_key_hex: hex::encode(&wrapped_key),
        wrapped_key,
        cert_hash,
        cert_hash_hex: hex::encode(cert_hash),
        payload_len,
        payload,
        unwrapped_spck,
        plaintext_tllv,
        checks,
        valid,
    })
}

/// Derive `(encryption_key, encryption_iv, integrity_key)` from a 16-byte SPC v3 master key.
pub fn derive_spc_v3_keys(master_key: &[u8]) -> Result<([u8; 16], [u8; 16], [u8; 16])> {
    if master_key.len() != 16 {
        return Err(KotoneError::InvalidInput(format!(
            "master_key must be 16 bytes, got {}",
            master_key.len()
        )));
    }
    let ek: [u8; 16] = aes128_ecb_encrypt(master_key, &SPC_V3_ENCRYPTION_KEY_SEED)?
        .try_into()
        .unwrap();
    let eiv: [u8; 16] = aes128_ecb_encrypt(master_key, &SPC_V3_ENCRYPTION_IV_SEED)?
        .try_into()
        .unwrap();
    let ik: [u8; 16] = aes128_ecb_encrypt(master_key, &SPC_V3_INTEGRITY_KEY_SEED)?
        .try_into()
        .unwrap();
    Ok((ek, eiv, ik))
}

/// Compute the 16-byte AES-128-CMAC transport integrity tag for an SPC v3 message.
pub fn compute_spc_v3_cmac(integrity_key: &[u8], data: &[u8]) -> Result<[u8; 16]> {
    if integrity_key.len() != 16 {
        return Err(KotoneError::InvalidInput(format!(
            "integrity_key must be 16 bytes, got {}",
            integrity_key.len()
        )));
    }
    let mut mac = <Cmac<Aes128> as Mac>::new_from_slice(integrity_key)
        .map_err(|e| KotoneError::Crypto(format!("CMAC init failed: {e}")))?;
    mac.update(data);
    Ok(mac.finalize().into_bytes().into())
}

/// Wrap a 16-byte-aligned TLLV stream into an SPC v3 container and return `(spc_bytes, master_key, data_iv)`.
pub fn build_spc_v3_container(
    plaintext_tllv: &[u8],
    cert_der: &[u8],
    master_key: Option<&[u8]>,
    protocol_version_uuid: &[u8; 16],
) -> Result<(Vec<u8>, [u8; 16], [u8; 16])> {
    if plaintext_tllv.is_empty() || plaintext_tllv.len() % 16 != 0 {
        return Err(KotoneError::InvalidInput(format!(
            "SPC v3 plaintext TLLV payload must be non-empty and 16-byte aligned, got {}",
            plaintext_tllv.len()
        )));
    }
    let mk: [u8; 16] = match master_key {
        Some(m) => {
            if m.len() != 16 {
                return Err(KotoneError::InvalidInput(format!(
                    "master_key must be 16 bytes, got {}",
                    m.len()
                )));
            }
            m.try_into().unwrap()
        }
        None => os_rand_bytes(16)?.try_into().unwrap(),
    };

    let leaf = select_leaf_cert(cert_der)?;
    let wrapped_key = rsa_oaep_sha256_encrypt(&leaf.public_key, &mk)?;
    let cert_hash_256: [u8; 32] = Sha256::digest(&leaf.der).into();
    let (enc_key, enc_iv, int_key) = derive_spc_v3_keys(&mk)?;
    let enc_payload = aes128_cbc_encrypt_nopad(&enc_key, &enc_iv, plaintext_tllv)?;

    let mut cmac_input = Vec::with_capacity(256 + 32 + 16 + enc_payload.len());
    cmac_input.extend_from_slice(&wrapped_key);
    cmac_input.extend_from_slice(&cert_hash_256);
    cmac_input.extend_from_slice(&[0u8; 12]);
    cmac_input.extend_from_slice(&(enc_payload.len() as u32).to_be_bytes());
    cmac_input.extend_from_slice(&enc_payload);

    let integrity_tag = compute_spc_v3_cmac(&int_key, &cmac_input)?;

    let mut raw = Vec::with_capacity(8 + 16 + cmac_input.len() + 16);
    raw.extend_from_slice(&SPC_V3_VERSION.to_be_bytes());
    raw.extend_from_slice(&SPC_V3_RESERVED.to_be_bytes());
    raw.extend_from_slice(protocol_version_uuid);
    raw.extend_from_slice(&cmac_input);
    raw.extend_from_slice(&integrity_tag);

    Ok((raw, mk, enc_iv))
}

#[derive(Debug, Clone)]
pub struct ParsedSpcV3 {
    pub valid: bool,
    pub version: Option<u32>,
    pub reserved: Option<u32>,
    pub protocol_version_uuid: Option<[u8; 16]>,
    pub wrapped_key: Vec<u8>,
    pub cert_hash_256: Option<[u8; 32]>,
    pub payload_length: usize,
    pub integrity_tag: Vec<u8>,
    pub master_key: Option<[u8; 16]>,
    pub encryption_key: Option<[u8; 16]>,
    pub data_iv: Option<[u8; 16]>,
    pub integrity_key: Option<[u8; 16]>,
    pub plaintext_tllv: Option<Vec<u8>>,
    pub checks: BTreeMap<String, bool>,
}

/// Parse and validate an SPC v3 binary container, optionally verifying CMAC and decrypting its TLLV payload.
pub fn parse_spc_v3_container(
    spc_bytes: &[u8],
    expected_cert_der: Option<&[u8]>,
    master_key: Option<&[u8]>,
    private_key: Option<&RsaPrivateKey>,
) -> Result<ParsedSpcV3> {
    let mut checks = BTreeMap::new();
    if spc_bytes.len() < SPC_V3_MIN_LEN {
        checks.insert("min_length".into(), false);
        return Ok(ParsedSpcV3 {
            valid: false,
            version: None,
            reserved: None,
            protocol_version_uuid: None,
            wrapped_key: Vec::new(),
            cert_hash_256: None,
            payload_length: 0,
            integrity_tag: Vec::new(),
            master_key: None,
            encryption_key: None,
            data_iv: None,
            integrity_key: None,
            plaintext_tllv: None,
            checks,
        });
    }
    checks.insert("min_length".into(), true);

    let version = u32::from_be_bytes(spc_bytes[0..4].try_into().unwrap());
    let reserved = u32::from_be_bytes(spc_bytes[4..8].try_into().unwrap());
    let proto_uuid: [u8; 16] = spc_bytes[8..24].try_into().unwrap();
    let wrapped_key = spc_bytes[24..280].to_vec();
    let cert_hash_256: [u8; 32] = spc_bytes[280..312].try_into().unwrap();
    let reserved_pad = &spc_bytes[312..324];
    let payload_length = u32::from_be_bytes(spc_bytes[324..328].try_into().unwrap()) as usize;
    let expected_total = SPC_V3_HEADER_LEN + payload_length + SPC_V3_INTEGRITY_TAG_LEN;

    checks.insert("version_is_3".into(), version == SPC_V3_VERSION);
    checks.insert("reserved_zero".into(), reserved == SPC_V3_RESERVED);
    checks.insert(
        "protocol_version_uuid".into(),
        proto_uuid == SPC_V3_PROTOCOL_VERSION_UUID,
    );
    checks.insert("reserved_pad_zero".into(), reserved_pad == [0u8; 12]);
    checks.insert(
        "payload_aligned_16".into(),
        payload_length > 0 && payload_length % 16 == 0,
    );
    let length_matches = spc_bytes.len() == expected_total;
    checks.insert("length_matches".into(), length_matches);

    if let Some(der) = expected_cert_der {
        let leaf = select_leaf_cert(der)?;
        let expected_sha256: [u8; 32] = Sha256::digest(&leaf.der).into();
        let eq: bool = cert_hash_256.ct_eq(&expected_sha256).into();
        checks.insert("cert_hash_matches".into(), eq);
    }

    let (enc_payload, integrity_tag) = if length_matches {
        (
            &spc_bytes[SPC_V3_HEADER_LEN..SPC_V3_HEADER_LEN + payload_length],
            spc_bytes[SPC_V3_HEADER_LEN + payload_length..].to_vec(),
        )
    } else {
        (&[][..], Vec::new())
    };

    let mut mk_resolved: Option<[u8; 16]> = None;
    if let Some(mk) = master_key {
        if mk.len() != 16 {
            return Err(KotoneError::InvalidInput(format!(
                "master_key must be 16 bytes, got {}",
                mk.len()
            )));
        }
        mk_resolved = Some(mk.try_into().unwrap());
    } else if let Some(pk) = private_key {
        if length_matches {
            match rsa_oaep_sha256_decrypt(pk, &wrapped_key) {
                Ok(dec) if dec.len() >= 16 => {
                    mk_resolved = Some(dec[..16].try_into().unwrap());
                    checks.insert("rsa_decrypt_ok".into(), true);
                }
                _ => {
                    checks.insert("rsa_decrypt_ok".into(), false);
                }
            }
        }
    }

    let mut enc_key_out = None;
    let mut enc_iv_out = None;
    let mut int_key_out = None;
    let mut plaintext_tllv = None;

    if let Some(mk) = mk_resolved {
        if length_matches && checks["payload_aligned_16"] {
            let (ek, eiv, ik) = derive_spc_v3_keys(&mk)?;
            let calc_cmac = compute_spc_v3_cmac(&ik, &spc_bytes[24..SPC_V3_HEADER_LEN + payload_length])?;
            let cmac_valid: bool = calc_cmac.ct_eq(&integrity_tag).into();
            checks.insert("cmac_valid".into(), cmac_valid);
            if cmac_valid {
                plaintext_tllv = Some(aes128_cbc_decrypt_nopad(&ek, &eiv, enc_payload)?);
            }
            enc_key_out = Some(ek);
            enc_iv_out = Some(eiv);
            int_key_out = Some(ik);
        }
    }

    let valid = checks.values().all(|&v| v);
    Ok(ParsedSpcV3 {
        valid,
        version: Some(version),
        reserved: Some(reserved),
        protocol_version_uuid: Some(proto_uuid),
        wrapped_key,
        cert_hash_256: Some(cert_hash_256),
        payload_length,
        integrity_tag,
        master_key: mk_resolved,
        encryption_key: enc_key_out,
        data_iv: enc_iv_out,
        integrity_key: int_key_out,
        plaintext_tllv,
        checks,
    })
}
