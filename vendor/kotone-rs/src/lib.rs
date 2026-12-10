//! kotone - offline SPC v2/v3 and CKC key-request container toolkit.

pub mod ckc;
pub mod container;
pub mod device_auth;
pub mod error;
pub mod fields;
pub mod generator;
pub mod guid;
mod guid_f1;
pub mod movieid;
pub mod options;
pub mod session_key;
pub mod tllv;

pub use ckc::{
    ckc_wrap_key, decrypt_ckc_slabs, inspect_ckc_slabs, parse_ckc, parse_extended_ck,
    parse_session_key_version, parse_slabs, unwrap_ckc, unwrap_ckc_extended, CkcError, CkcKey,
    CkcMessage, CkcMetadata, ExtendedCkPayload, SessionKeyVersionInfo, Slab,
};
pub use container::{
    aes128_cbc_decrypt_nopad, aes128_cbc_encrypt_nopad, aes128_ecb_decrypt, aes128_ecb_encrypt,
    build_spc, build_spc_v3_container, cert_sha1, compute_spc_v3_cmac, derive_spc_v3_keys,
    parse_spc, parse_spc_v3_container, rsa_oaep_sha256_decrypt, rsa_oaep_sha256_encrypt,
    select_leaf_cert, split_der_certs, LeafCertInfo, ParsedSpcV2, ParsedSpcV3, SPC_V2_HEADER_LEN,
    SPC_V2_VERSION, SPC_V3_HEADER_LEN, SPC_V3_INTEGRITY_TAG_LEN, SPC_V3_MIN_LEN,
    SPC_V3_PROTOCOL_VERSION_UUID, SPC_V3_VERSION,
};
pub use device_auth::{
    decode_ext_device_auth_block, decode_macos_device_identity_value,
    encode_ext_device_auth_block, encode_ext_device_auth_plaintext, encode_ext_device_auth_value,
    encode_macos_device_identity_from_uuid, encode_macos_device_identity_value,
    ExtDeviceAuthBlockParams,
};
pub use error::{KotoneError, Result};
pub use fields::{
    build_ext_device_auth_body, build_offline_sync_value, decrypt_ext_device_auth_body,
    sample_default_layout, sample_gap_decoys, sample_semantic_pad_len,
};
pub use generator::{
    apply_tllv_options, build_spc_v3_video, generate, generate_to_file, inspect_spc, InspectResult,
    SpcRequest, SpcResult, SpcSummary,
};
pub use guid::{
    build_guid, f1, f1_digest20, f4, normalize_android_id, parse_guid, verify_guid, DEFAULT_F2,
    OBSERVED_F2, SEGMENT_LENGTHS,
};
pub use movieid::{
    generate_movie_id, is_valid_movie_id, mt_init_state, mt_temper, mt_twist, MovieIdGenerator,
};
pub use options::{transform_tllv_stream, SpcTllvOptions};
pub use session_key::{
    build_session_key_r1, derive_hu_from_config, dfunc, stage1, stage3, stage5_aes3,
    verify_session_key_r1, SessionKeyR1Inputs,
};
pub use tllv::{
    build_tllv_stream, pack_tllv_block, parse_tllv_stream, FixedByteRng, GapSpec, OsRng,
    PaddingBlockSpec, RngLike, SeededRng, StreamLayout, TllvBlock, TllvStreamOptions,
    ALL_SEMANTIC_TAGS, EXTENDED_TAGS,
};
