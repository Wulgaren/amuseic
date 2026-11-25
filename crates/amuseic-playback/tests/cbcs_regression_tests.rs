use aes::Aes128;
use aes::cipher::{BlockEncryptMut, KeyIvInit};
use amuseic_playback::cenc::{EncryptionScheme, TrackEncryptionDefaults, decrypt_fragment_buffer};
use std::collections::HashMap;

fn bmff_box(fourcc: &[u8; 4], payload: &[u8]) -> Vec<u8> {
    let total = (8 + payload.len()) as u32;
    let mut out = Vec::with_capacity(total as usize);
    out.extend_from_slice(&total.to_be_bytes());
    out.extend_from_slice(fourcc);
    out.extend_from_slice(payload);
    out
}

#[test]
fn decrypts_apple_multi_trun_0_0_cbcs_with_constant_iv_and_zero_kid_fallback() {
    let key = [0x42u8; 16];
    let iv = [0x17u8; 16];
    let real_kid = [0x99u8; 16];

    let mut plain_samples = Vec::new();
    let mut encrypted_mdat_payload = Vec::new();
    for s in 0..4u8 {
        let sample: Vec<u8> = (0..100u8)
            .map(|i| s.wrapping_mul(31).wrapping_add(i))
            .collect();
        plain_samples.push(sample.clone());

        let mut enc_sample = sample;
        let mut enc = cbc::Encryptor::<Aes128>::new((&key).into(), (&iv).into());
        for blk in 0..6 {
            let off = blk * 16;
            let block = aes::cipher::generic_array::GenericArray::from_mut_slice(
                &mut enc_sample[off..off + 16],
            );
            enc.encrypt_block_mut(block);
        }
        encrypted_mdat_payload.extend_from_slice(&enc_sample);
    }

    let mut trun1_p = Vec::new();
    trun1_p.extend_from_slice(&[0u8, 0, 0x02, 0x00]);
    trun1_p.extend_from_slice(&2u32.to_be_bytes());
    trun1_p.extend_from_slice(&100u32.to_be_bytes());
    trun1_p.extend_from_slice(&100u32.to_be_bytes());
    let trun1 = bmff_box(b"trun", &trun1_p);

    let mut trun2_p = Vec::new();
    trun2_p.extend_from_slice(&[0u8, 0, 0x02, 0x00]);
    trun2_p.extend_from_slice(&2u32.to_be_bytes());
    trun2_p.extend_from_slice(&100u32.to_be_bytes());
    trun2_p.extend_from_slice(&100u32.to_be_bytes());
    let trun2 = bmff_box(b"trun", &trun2_p);

    let mut senc_p = Vec::new();
    senc_p.extend_from_slice(&[0u8, 0, 0, 0x02]);
    senc_p.extend_from_slice(&4u32.to_be_bytes());
    for _ in 0..4 {
        senc_p.extend_from_slice(&1u16.to_be_bytes());
        senc_p.extend_from_slice(&0u16.to_be_bytes());
        senc_p.extend_from_slice(&100u32.to_be_bytes());
    }
    let senc = bmff_box(b"senc", &senc_p);

    let mut traf_p = Vec::new();
    traf_p.extend_from_slice(&trun1);
    traf_p.extend_from_slice(&trun2);
    traf_p.extend_from_slice(&senc);
    let traf = bmff_box(b"traf", &traf_p);
    let moof = bmff_box(b"moof", &traf);
    let mdat = bmff_box(b"mdat", &encrypted_mdat_payload);

    let mut frag = Vec::new();
    frag.extend_from_slice(&moof);
    frag.extend_from_slice(&mdat);

    let defaults = TrackEncryptionDefaults {
        scheme: EncryptionScheme::Cbcs,
        original_format: *b"mp4a",
        crypt_byte_block: 0,
        skip_byte_block: 0,
        is_protected: true,
        per_sample_iv_size: 0,
        default_kid: [0u8; 16],
        default_constant_iv: Some(iv.to_vec()),
        default_sample_description_index: 1,
        default_sample_size: 0,
        extra_descriptions: Vec::new(),
    };
    let mut keys = HashMap::new();
    keys.insert(real_kid, key);

    let decrypted = decrypt_fragment_buffer(&frag, Some(&defaults), &keys).expect("cbcs decrypt");
    let mdat_off = moof.len() + 8;
    for (idx, expected) in plain_samples.iter().enumerate() {
        let got = &decrypted[mdat_off + idx * 100..mdat_off + (idx + 1) * 100];
        assert_eq!(got, expected.as_slice(), "sample {idx} mismatch");
    }
}

#[test]
fn decrypts_cbcs_with_trex_default_desc_2_senc_iv_and_split_subsamples() {
    let key1 = [0x11u8; 16];
    let key2 = [0x55u8; 16];
    let kid1 = [0x01u8; 16];
    let kid2 = [0x02u8; 16];
    let iv_sample = [0x33u8; 16];

    let plain_sample: Vec<u8> = (0..40u8)
        .map(|i| i.wrapping_mul(7).wrapping_add(3))
        .collect();
    let mut enc_contiguous = Vec::new();
    enc_contiguous.extend_from_slice(&plain_sample[4..14]);
    enc_contiguous.extend_from_slice(&plain_sample[18..40]);
    let mut enc = cbc::Encryptor::<Aes128>::new((&key2).into(), (&iv_sample).into());
    for blk in 0..2 {
        let off = blk * 16;
        let block = aes::cipher::generic_array::GenericArray::from_mut_slice(
            &mut enc_contiguous[off..off + 16],
        );
        enc.encrypt_block_mut(block);
    }

    let mut encrypted_sample = plain_sample.clone();
    encrypted_sample[4..14].copy_from_slice(&enc_contiguous[..10]);
    encrypted_sample[18..40].copy_from_slice(&enc_contiguous[10..32]);

    let mut tfhd_p = Vec::new();
    tfhd_p.extend_from_slice(&[0u8, 0, 0, 0]);
    tfhd_p.extend_from_slice(&1u32.to_be_bytes());
    let tfhd = bmff_box(b"tfhd", &tfhd_p);

    let mut trun_p = Vec::new();
    trun_p.extend_from_slice(&[0u8, 0, 0x02, 0x00]);
    trun_p.extend_from_slice(&1u32.to_be_bytes());
    trun_p.extend_from_slice(&40u32.to_be_bytes());
    let trun = bmff_box(b"trun", &trun_p);

    let mut senc_p = Vec::new();
    senc_p.extend_from_slice(&[0u8, 0, 0, 0x02]);
    senc_p.extend_from_slice(&1u32.to_be_bytes());
    senc_p.extend_from_slice(&iv_sample);
    senc_p.extend_from_slice(&2u16.to_be_bytes());
    senc_p.extend_from_slice(&4u16.to_be_bytes());
    senc_p.extend_from_slice(&10u32.to_be_bytes());
    senc_p.extend_from_slice(&4u16.to_be_bytes());
    senc_p.extend_from_slice(&22u32.to_be_bytes());
    let senc = bmff_box(b"senc", &senc_p);

    let mut traf_p = Vec::new();
    traf_p.extend_from_slice(&senc);
    traf_p.extend_from_slice(&tfhd);
    traf_p.extend_from_slice(&trun);
    let traf = bmff_box(b"traf", &traf_p);
    let moof = bmff_box(b"moof", &traf);
    let mdat = bmff_box(b"mdat", &encrypted_sample);

    let mut frag = Vec::new();
    frag.extend_from_slice(&moof);
    frag.extend_from_slice(&mdat);

    let desc2 = TrackEncryptionDefaults {
        scheme: EncryptionScheme::Cbcs,
        original_format: *b"alac",
        crypt_byte_block: 0,
        skip_byte_block: 0,
        is_protected: true,
        per_sample_iv_size: 16,
        default_kid: kid2,
        default_constant_iv: None,
        default_sample_description_index: 2,
        default_sample_size: 0,
        extra_descriptions: Vec::new(),
    };
    let defaults = TrackEncryptionDefaults {
        scheme: EncryptionScheme::Cbcs,
        original_format: *b"alac",
        crypt_byte_block: 0,
        skip_byte_block: 0,
        is_protected: true,
        per_sample_iv_size: 0,
        default_kid: kid1,
        default_constant_iv: Some([0x22u8; 16].to_vec()),
        default_sample_description_index: 2,
        default_sample_size: 0,
        extra_descriptions: vec![desc2],
    };

    let mut keys = HashMap::new();
    keys.insert(kid1, key1);
    keys.insert(kid2, key2);

    let decrypted = decrypt_fragment_buffer(&frag, Some(&defaults), &keys).expect("cbcs decrypt");
    let mdat_off = moof.len() + 8;
    assert_eq!(&decrypted[mdat_off..mdat_off + 40], plain_sample.as_slice());
}
