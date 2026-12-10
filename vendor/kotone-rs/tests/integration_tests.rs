//! Integration tests ported from the Python kotone test suite.

use rcgen::{CertificateParams, KeyPair};
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::RsaPrivateKey;
use sha1::{Digest, Sha1};

use kotone::ckc::{
    self, HDCP_NOT_REQUIRED, HDCP_TYPE_0, SECURITY_LEVEL_BASELINE, SESSION_KEY_GENERIC,
    SESSION_KEY_VIDEO, TAG_ENCRYPTED_CK, TAG_EXTENDED_CK, TAG_HDCP, TAG_R1,
    TAG_SECURITY_LEVEL_REQUIRED, TAG_SESSION_KEY_VERSION_USED,
};
use kotone::container::{
    aes128_cbc_encrypt_nopad, aes128_ecb_encrypt, build_spc, build_spc_v3_container, parse_spc,
    parse_spc_v3_container, SPC_V2_VERSION, SPC_V3_HEADER_LEN, SPC_V3_INTEGRITY_TAG_LEN,
};
use kotone::device_auth::{
    decode_ext_device_auth_block, encode_ext_device_auth_block,
    encode_macos_device_identity_from_uuid, encode_macos_device_identity_value,
    ExtDeviceAuthBlockParams, EXT_DEVICE_AUTH_TYPE_MACOS, MACOS_DEVICE_IDENTITY_LEN,
};
use kotone::fields::{
    build_ext_device_auth_body, build_offline_sync_value, decrypt_ext_device_auth_body,
    sample_default_layout, sample_gap_decoys, sample_semantic_pad_len,
};
use kotone::generator::{apply_tllv_options, build_spc_v3_video, generate, inspect_spc, SpcRequest};
use kotone::guid::{self, DEFAULT_F2, OBSERVED_F2};
use kotone::movieid::{generate_movie_id, is_valid_movie_id, mt_init_state, MovieIdGenerator};
use kotone::options::{
    self, SpcTllvOptions, CAPABILITIES_BASELINE, CAPABILITIES_MAIN, DEVICE_TYPE_MAC,
    KEY_FORMAT_EXTENDED_ALT, KEY_FORMAT_V1_ENCRYPTED_CK, KEY_FORMAT_VIDEO_EXTENDED,
    SECURITY_LEVEL_MAIN, SKR1_V3_VERSION_UUID, STREAMING_INDICATOR_AIRPLAY,
    STREAMING_INDICATOR_AV_ADAPTER,
};
use kotone::session_key::{
    build_session_key_r1, derive_hu_from_config, dfunc, stage1, stage3, stage5_aes3,
    verify_session_key_r1, SessionKeyR1Inputs,
};
use kotone::tllv::{
    build_tllv_stream, pack_tllv_block, parse_tllv_stream, FixedByteRng, SeededRng,
    TllvStreamOptions, TAG_APPLE_SILICON_ATTESTATION, TAG_APPLE_SILICON_CHIP_ID,
    TAG_DEVICE_IDENTITY, TAG_EXT_DEVICE_AUTH_BLOCK, TAG_MACOS_PLATFORM_EXT,
    TAG_PROTOCOL_VERSION_USED, TAG_R2, TAG_R2_V3, TAG_RETURN_REQUEST, TAG_SKR1_V3,
    TAG_WINDOWS_EXT_CONTEXT, TAG_WINDOWS_EXT_FLAGS,
};

struct TestRng;
impl rsa::rand_core::RngCore for TestRng {
    fn next_u32(&mut self) -> u32 {
        let mut b = [0u8; 4];
        self.fill_bytes(&mut b);
        u32::from_le_bytes(b)
    }
    fn next_u64(&mut self) -> u64 {
        let mut b = [0u8; 8];
        self.fill_bytes(&mut b);
        u64::from_le_bytes(b)
    }
    fn fill_bytes(&mut self, dest: &mut [u8]) {
        getrandom::getrandom(dest).expect("getrandom failed");
    }
    fn try_fill_bytes(
        &mut self,
        dest: &mut [u8],
    ) -> std::result::Result<(), rsa::rand_core::Error> {
        getrandom::getrandom(dest).map_err(|e| {
            rsa::rand_core::Error::from(std::num::NonZeroU32::new(e.code().get()).unwrap())
        })
    }
}
impl rsa::rand_core::CryptoRng for TestRng {}

fn make_cert(bits: usize, common_name: &str) -> (RsaPrivateKey, Vec<u8>) {
    let mut rng = TestRng;
    let key = RsaPrivateKey::new(&mut rng, bits).unwrap();
    let pem = key.to_pkcs8_pem(LineEnding::LF).unwrap();
    let kp = KeyPair::from_pem(&pem).unwrap();
    let cert = CertificateParams::new(vec![common_name.to_string()])
        .unwrap()
        .self_signed(&kp)
        .unwrap();
    (key, cert.der().to_vec())
}

fn make_bundle() -> (RsaPrivateKey, Vec<u8>) {
    let (_, first_der) = make_cert(2048, "fps intermediate");
    let (leaf_key, leaf_der) = make_cert(2048, "fps leaf");
    let mut bundle = first_der;
    bundle.extend_from_slice(&leaf_der);
    (leaf_key, bundle)
}

#[test]
fn test_dfunc_known_vectors() {
    let vectors = [
        ("00".repeat(21), "71ed32da851af7908977b2c5ec42dcd2"),
        ("ff".repeat(21), "641325568668b237d541f7c052d63904"),
        (
            format!("01{}", "00".repeat(20)),
            "fabc6847941069fbc88738eb33f3ba12",
        ),
        (
            format!("40{}", "00".repeat(20)),
            "a4cee8f3e1629e4fa896647d2cc9b2a3",
        ),
    ];
    for (r2_hex, expected_hex) in vectors {
        let r2 = hex::decode(&r2_hex).unwrap();
        let expected = hex::decode(expected_hex).unwrap();
        assert_eq!(dfunc(&r2).unwrap().as_slice(), expected.as_slice());
    }
}

#[test]
fn test_dfunc_composition() {
    let r2 = hex::decode("178cbd2a46e370c8a6041563fc3b462268b09356fb").unwrap();
    let h16 = stage1(&r2).unwrap();
    let s3 = stage3(&r2).unwrap();
    let y = stage5_aes3(&h16).unwrap();
    let mut xored = [0u8; 16];
    for i in 0..16 {
        xored[i] = y[i] ^ s3[i];
    }
    assert_eq!(dfunc(&r2).unwrap(), xored);
}

#[test]
fn test_derive_hu_from_config() {
    let expected: [u8; 20] = Sha1::digest(b"0123456789ABCDEF").into();
    assert_eq!(derive_hu_from_config(Some("0123456789abcdef"), None), expected);
}

#[test]
fn test_session_key_roundtrip() {
    let r2 = [0u8; 21];
    let mut rng = SeededRng::new(9);
    let (blob, integrity) =
        build_session_key_r1(&r2, SessionKeyR1Inputs::default(), Some(&mut rng)).unwrap();
    assert_eq!(blob.len(), 112);
    let check = verify_session_key_r1(&r2, &blob, &integrity).unwrap();
    assert!(check.valid);
    let mut bad = integrity;
    bad[0] ^= 0xFF;
    assert!(!verify_session_key_r1(&r2, &blob, &bad).unwrap().valid);
}

#[test]
fn test_guid_known_f1_pairs() {
    let pairs = [
        ("4b83c5e60a33f2d6", "2c3362d531abd4c8b7ad8024e64f1d0a63ca"),
        ("ffffffffffffffff", "d2acbf71a51822f7a3c82a5f91f1089d5ccd"),
        ("0000000000000000", "8b8b4e6a39ef24afd3bd1de82b7c0ccebfd0"),
        ("0123456789abcdef", "7fbe646bcd4d162291e240cfa89313660770"),
        ("deadbeefcafebabe", "1b3ab6cab41bc775742b2b664a973067b530"),
        ("000000000a33f2d6", "320e22e290319bcf31d5a4991b0c3b57a17a"),
        ("4b83c5e600000000", "3e86f19e503a64fe85fe00cbdbc5c1e278c6"),
    ];
    for (aid, expected) in pairs {
        assert_eq!(hex::encode(guid::f1(aid).unwrap()), expected);
    }
    let d20 = guid::f1_digest20("4b83c5e60a33f2d6").unwrap();
    assert_eq!(&d20[..18], &guid::f1("4b83c5e60a33f2d6").unwrap());
}

#[test]
fn test_build_and_verify_guid() {
    let expected = "2c3362d531abd4c8b7ad8024e64f1d0a63ca.00000000000000.00000000000000.56630dc1f5028e.00000000000000.00000000000000";
    let g = guid::build_guid("4b83c5e60a33f2d6", None, None).unwrap();
    assert_eq!(g, expected);
    assert_eq!(g.len(), 111);

    let g_obs = guid::build_guid("4b83c5e60a33f2d6", Some(OBSERVED_F2), None).unwrap();
    assert_eq!(g_obs.split('.').nth(1), Some(OBSERVED_F2));
    assert_eq!(g.split('.').nth(1), Some(DEFAULT_F2));

    assert!(guid::verify_guid(&g, "4b83c5e60a33f2d6").unwrap().valid);
    assert!(!guid::verify_guid(&g, "0123456789abcdef").unwrap().valid);
    assert!(guid::build_guid("xyz", None, None).is_err());
    assert!(guid::build_guid("0123456789abcdef", Some("abc.defghijklm"), None).is_err());
    assert!(guid::parse_guid("a.b.c").is_err());
}

#[test]
fn test_movie_id() {
    let st = mt_init_state(5489);
    assert_eq!(st[0], 5489);
    assert_eq!(
        st[1],
        1812433253u32.wrapping_mul(5489 ^ (5489 >> 30)).wrapping_add(1)
    );
    let a = generate_movie_id(Some(12345)).unwrap();
    let b = generate_movie_id(Some(12345)).unwrap();
    assert_eq!(a, b);
    assert!(is_valid_movie_id(a));
    assert_ne!(
        generate_movie_id(Some(1)).unwrap(),
        generate_movie_id(Some(2)).unwrap()
    );
    let mut gen = MovieIdGenerator::from_seed(7);
    let trace = gen.next_movie_id_with_trace();
    assert_eq!(trace.twists, trace.words);
    assert!(gen.mti < 624);
}

#[test]
fn test_device_auth_golden_vectors() {
    let g0_expected = hex::decode(
        "0000000200000050\
         1324c4b50303385691aea05f252e8267\
         010d6d3bb1ea8ab4e55ce566cd0c743e\
         481bb505a60780a7a30f7c1e4b622062\
         33738fe21710bcbdde50d7b50d6c0dca\
         4b005bab277a16c037d333bd7e7a9f42",
    )
    .unwrap();
    let g1_expected = hex::decode(
        "0000000200000050\
         e92c2ed8770c3303ccd8a474b1bf1d54\
         3f5e496ece14006f6f70ee309e227166\
         8baf0498615a6ba3d9d8b76abdd7640f\
         ed5a122007bb2efa2d068ce27436b5c2\
         c3a3ec4739599e7f8c4c71cf8a672dbf",
    )
    .unwrap();

    let pt0 = [0u8; 80];
    let pt1: Vec<u8> = (0u8..80).collect();

    let b0 = encode_ext_device_auth_block(ExtDeviceAuthBlockParams {
        plaintext_body: Some(&pt0),
        ..Default::default()
    })
    .unwrap();
    let b1 = encode_ext_device_auth_block(ExtDeviceAuthBlockParams {
        plaintext_body: Some(&pt1),
        ..Default::default()
    })
    .unwrap();
    assert_eq!(b0, g0_expected);
    assert_eq!(b1, g1_expected);
    assert_eq!(decode_ext_device_auth_block(&b0).unwrap().plaintext_body, pt0);
    assert_eq!(
        decode_ext_device_auth_block(&b1).unwrap().plaintext_body.as_slice(),
        pt1.as_slice()
    );
}

#[test]
fn test_macos_device_identity_roundtrip() {
    let uuid_bytes = hex::decode("0123456789abcdef0123456789abcdef").unwrap();
    let dev_id = encode_macos_device_identity_value(&uuid_bytes, 1, 2, 0x001A_0703).unwrap();
    assert_eq!(dev_id.len(), MACOS_DEVICE_IDENTITY_LEN);
    assert_eq!(
        dev_id,
        hex::decode("00000001000000020123456789abcdef0123456789abcdef0000000000000000001a0703")
            .unwrap()
    );

    let uuid_str = "12345678-9ABC-DEF0-1234-56789ABCDEF0";
    let encoded =
        encode_macos_device_identity_from_uuid(&uuid_str.to_lowercase(), 1, 0, 0x001A_0703)
            .unwrap();
    let decoded = SpcTllvOptions::decode_macos_device_identity_value(&encoded).unwrap();
    assert_eq!(decoded.platform_uuid_str, uuid_str);
    assert_eq!(decoded.os_version, 0x001A_0703);
}

#[test]
fn test_ckc_v1_and_extended_roundtrip() {
    let r1: Vec<u8> = (0u8..44).collect();
    let seed: Vec<u8> = (0u8..16).collect();
    let sk: Vec<u8> = (16u8..32).collect();
    let content_key: Vec<u8> = (32u8..48).collect();
    let content_iv: Vec<u8> = (48u8..64).collect();

    let mut rng = FixedByteRng::new(0, vec![]);
    let enc_key = aes128_ecb_encrypt(&sk, &content_key).unwrap();
    let mut ck_val = content_iv.clone();
    ck_val.extend_from_slice(&enc_key);

    let mut plain = pack_tllv_block(TAG_R1, &r1, &mut rng, 0);
    plain.extend_from_slice(&pack_tllv_block(TAG_ENCRYPTED_CK, &ck_val, &mut rng, 0));

    let iv: Vec<u8> = (16u8..32).collect();
    let wrap_key = ckc::ckc_wrap_key(&r1, &seed).unwrap();
    let ct = aes128_cbc_encrypt_nopad(&wrap_key, &iv, &plain).unwrap();

    let mut blob = Vec::new();
    blob.extend_from_slice(&1u32.to_be_bytes());
    blob.extend_from_slice(&0u32.to_be_bytes());
    blob.extend_from_slice(&iv);
    blob.extend_from_slice(&(ct.len() as u32).to_be_bytes());
    blob.extend_from_slice(&ct);

    let msg = ckc::parse_ckc(&blob).unwrap();
    let res = ckc::unwrap_ckc(&msg, &r1, &seed, &sk).unwrap();
    assert_eq!(res.key, content_key);
    assert_eq!(res.iv.as_slice(), content_iv.as_slice());
    assert!(ckc::unwrap_ckc(&msg, &[0u8; 44], &seed, &sk).is_err());

    // Extended CKC
    let c0_iv = hex::decode("3ae4f55995491e7afed41100600534a6").unwrap();
    let ext_blob: Vec<u8> = (0u8..=255).chain(0u8..192).collect();
    let mut ext_ck_val = Vec::new();
    ext_ck_val.extend_from_slice(&0x20u32.to_be_bytes());
    ext_ck_val.extend_from_slice(&(ext_blob.len() as u32).to_be_bytes());
    ext_ck_val.extend_from_slice(&c0_iv);
    ext_ck_val.extend_from_slice(&(0u8..16).collect::<Vec<u8>>());
    ext_ck_val.extend_from_slice(&1u32.to_be_bytes());
    ext_ck_val.extend_from_slice(&0xEEAF_6EA4u32.to_be_bytes());
    ext_ck_val.extend_from_slice(&[0u8; 4]);
    ext_ck_val.extend_from_slice(&(0u8..20).collect::<Vec<u8>>());
    ext_ck_val.extend_from_slice(&ext_blob);

    let mut skv = Vec::new();
    skv.extend_from_slice(&1u32.to_be_bytes());
    skv.extend_from_slice(&0u32.to_be_bytes());
    skv.extend_from_slice(&SESSION_KEY_GENERIC.to_be_bytes());

    let mut hdcp = Vec::new();
    hdcp.extend_from_slice(&HDCP_NOT_REQUIRED.to_be_bytes());
    hdcp.extend_from_slice(&0u64.to_be_bytes());

    let mut sec = Vec::new();
    sec.extend_from_slice(&1u32.to_be_bytes());
    sec.extend_from_slice(&0u32.to_be_bytes());
    sec.extend_from_slice(&SECURITY_LEVEL_BASELINE.to_be_bytes());

    let mut ext_plain = pack_tllv_block(TAG_R1, &r1, &mut rng, 0);
    ext_plain.extend_from_slice(&pack_tllv_block(TAG_EXTENDED_CK, &ext_ck_val, &mut rng, 0));
    ext_plain.extend_from_slice(&pack_tllv_block(
        TAG_SESSION_KEY_VERSION_USED,
        &skv,
        &mut rng,
        0,
    ));
    ext_plain.extend_from_slice(&pack_tllv_block(TAG_HDCP, &hdcp, &mut rng, 0));
    ext_plain.extend_from_slice(&pack_tllv_block(
        TAG_SECURITY_LEVEL_REQUIRED,
        &sec,
        &mut rng,
        0,
    ));

    let ext_ct = aes128_cbc_encrypt_nopad(&wrap_key, &iv, &ext_plain).unwrap();
    let mut ext_msg_bytes = Vec::new();
    ext_msg_bytes.extend_from_slice(&1u32.to_be_bytes());
    ext_msg_bytes.extend_from_slice(&0x0000_3611u32.to_be_bytes());
    ext_msg_bytes.extend_from_slice(&iv);
    ext_msg_bytes.extend_from_slice(&(ext_ct.len() as u32).to_be_bytes());
    ext_msg_bytes.extend_from_slice(&ext_ct);

    let ext_msg = ckc::parse_ckc(&ext_msg_bytes).unwrap();
    let (ext, meta, slabs) = ckc::unwrap_ckc_extended(&ext_msg, &r1, &seed).unwrap();
    assert_eq!(ext.primary_len, 0x20);
    assert_eq!(ext.extended_len, 0x1C0);
    assert_eq!(ext.header_magic, 0xEEAF_6EA4);
    assert_eq!(meta.hdcp_level.as_deref(), Some("none"));
    assert_eq!(meta.security_level_required.as_deref(), Some("baseline"));
    assert_eq!(slabs.len(), 5);
}

#[test]
fn test_options_presets_and_v3_video() {
    let win = SpcTllvOptions::windows_client();
    assert_eq!(
        hex::encode(win.encode_security_level_report()),
        "00000001000000004e7fd92421d588b400000000"
    );
    assert_eq!(
        hex::encode(win.encode_capabilities()),
        "0000000000000000000000000000007f"
    );
    assert_eq!(
        hex::encode(win.encode_supported_key_formats().unwrap()),
        "000000010000000000000003ffffffffaf0e3d5a00000000476b5220ffffffffa628ef83"
    );

    let (priv_key, cert_der) = make_bundle();
    let dev_id =
        encode_macos_device_identity_from_uuid("A1B2C3D4-E5F6-4789-ABCD-0123456789AB", 1, 0, 0x001A_0703)
            .unwrap();
    let ext_auth = encode_ext_device_auth_block(ExtDeviceAuthBlockParams {
        cert_der: Some(&cert_der),
        nonce: Some(&[0x11; 16]),
        session_material: Some(&[0x22; 32]),
        auth_type: EXT_DEVICE_AUTH_TYPE_MACOS,
        ..Default::default()
    })
    .unwrap();
    let mac_ext = [1, 2, 3, 4, 5, 6, 7, 8];
    let as_attest = vec![0x55; 36];
    let as_chip: Vec<u8> = (0u8..28).collect();
    let r2_v3 = vec![0x33; 21];
    let mut sk_r1_v3 = SKR1_V3_VERSION_UUID.to_vec();
    sk_r1_v3.extend_from_slice(&[0x44; 80]);

    let mut opts = SpcTllvOptions::macos_v3_video(true);
    opts.ext_device_auth = Some(ext_auth.clone());
    opts.device_identity = Some(dev_id.clone());
    opts.macos_platform_ext = Some(mac_ext.to_vec());
    opts.apple_silicon_attestation = Some(as_attest.clone());
    opts.apple_silicon_chip_id = Some(as_chip.clone());
    opts.r2_v3 = Some(r2_v3.clone());
    opts.sk_r1_v3 = Some(sk_r1_v3.clone());

    let res = build_spc_v3_video(
        &cert_der,
        "skd://example.invalid/p1503996182/c2",
        6_798_854_408,
        None,
        None,
        Some(19),
        Some(1_700_000_000),
        Some(opts),
    )
    .unwrap();

    assert_eq!(res.summary.spc_version, Some(3));
    assert_eq!(res.summary.has_video_session_key, Some(true));

    let insp = inspect_spc(&res.data, Some(&cert_der), None, Some(&priv_key)).unwrap();
    assert!(insp.valid);
    assert!(insp.decrypted);
    let tllvs = insp.tllvs.unwrap();
    assert!(tllvs.iter().any(|b| b.tag == TAG_R2_V3 && b.value == r2_v3));
    assert!(tllvs.iter().any(|b| b.tag == TAG_SKR1_V3 && b.value == sk_r1_v3));
    assert!(tllvs.iter().any(|b| b.tag == TAG_MACOS_PLATFORM_EXT && b.value == mac_ext));
    assert!(tllvs.iter().any(|b| b.tag == TAG_APPLE_SILICON_ATTESTATION && b.value == as_attest));
    assert!(tllvs.iter().any(|b| b.tag == TAG_APPLE_SILICON_CHIP_ID && b.value == as_chip));
}

#[test]
fn test_spc_v2_and_v3_container_roundtrip_and_tamper() {
    let (priv_key, cert_der) = make_cert(2048, "container test");
    let plain: Vec<u8> = (0..4).flat_map(|_| 0u8..16).collect();
    let spck = [0x42u8; 16];
    let iv = [0x24u8; 16];

    let spc = build_spc(&plain, &cert_der, Some(&spck), Some(&iv)).unwrap();
    let parsed = parse_spc(&spc, Some(&cert_der), None, None, Some(&priv_key)).unwrap();
    assert!(parsed.valid);
    assert_eq!(parsed.plaintext_tllv.unwrap(), plain);

    let (v3, _, _) =
        build_spc_v3_container(&plain, &cert_der, Some(&spck), &kotone::SPC_V3_PROTOCOL_VERSION_UUID)
            .unwrap();
    let parsed_v3 = parse_spc_v3_container(&v3, Some(&cert_der), None, Some(&priv_key)).unwrap();
    assert!(parsed_v3.valid);
    assert_eq!(parsed_v3.plaintext_tllv.unwrap(), plain);

    let mut tampered = v3;
    tampered[SPC_V3_HEADER_LEN + 2] ^= 0x01;
    let bad = parse_spc_v3_container(&tampered, Some(&cert_der), None, Some(&priv_key)).unwrap();
    assert!(!bad.valid);
    assert_eq!(bad.checks.get("cmac_valid"), Some(&false));
}

#[test]
fn test_fields_and_generator_end_to_end() {
    let (priv_key, cert_der) = make_bundle();
    let mut rng = SeededRng::new(7);
    let body = build_ext_device_auth_body(&cert_der, None, None, Some(&mut rng)).unwrap();
    assert!(decrypt_ext_device_auth_body(&body, Some(&cert_der)).unwrap().valid);

    let off = build_offline_sync_value(Some(&mut rng), None).unwrap();
    assert_eq!(off.len(), 40);
    assert_eq!(&off[..4], &[0, 0, 0, 0]);

    let mut req = SpcRequest::new(cert_der.clone(), "skd://example.invalid/p1479599888/c6");
    req.adam_id = 1_479_599_888;
    req.now = Some(1_700_000_000);
    req.seed = Some(7);

    let r1 = generate(&req).unwrap();
    let r2 = generate(&req).unwrap();
    assert_eq!(r1.tllv, r2.tllv);
    assert_eq!(r1.data[..24], r2.data[..24]);
    assert_eq!(r1.data[280..], r2.data[280..]);

    let insp = inspect_spc(&r1.data, Some(&cert_der), None, Some(&priv_key)).unwrap();
    assert!(insp.valid);
    assert!(insp.decrypted);
    let blocks = insp.blocks.unwrap();
    assert_eq!(blocks.iter().filter(|b| b.is_semantic).count(), 19);
}
