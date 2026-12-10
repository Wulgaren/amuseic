//! Command line interface: `kotone {generate,inspect,guid,parse-guid,selftest}`.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process;

use clap::{Parser, Subcommand};
use rcgen::{CertificateParams, KeyPair};
use rsa::pkcs1::DecodeRsaPrivateKey;
use rsa::pkcs8::{DecodePrivateKey, EncodePrivateKey, LineEnding};
use rsa::RsaPrivateKey;
use serde_json::json;

use kotone::error::{KotoneError, Result};
use kotone::generator::{generate, generate_to_file, inspect_spc, SpcRequest};
use kotone::guid::{build_guid, f1, parse_guid, verify_guid, DEFAULT_F2};

#[derive(Parser)]
#[command(
    name = "kotone",
    version,
    about = "Offline SPC v2 key-request container toolkit."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Build an SPC v2 message from a certificate bundle.
    Generate {
        #[arg(long)]
        cert: PathBuf,
        #[arg(long)]
        keyuri: String,
        #[arg(short, long)]
        output: PathBuf,
        #[arg(long, default_value_t = 0)]
        adamid: u64,
        #[arg(long)]
        config: Option<String>,
        #[arg(long)]
        movieid: Option<String>,
        #[arg(long)]
        now: Option<u32>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        spck: Option<String>,
        #[arg(long)]
        iv: Option<String>,
        #[arg(long)]
        r2: Option<String>,
        #[arg(long)]
        session_key_r1: Option<String>,
        #[arg(long)]
        session_key_r1_integrity: Option<String>,
        #[arg(long)]
        sk: Option<String>,
        #[arg(long)]
        hu: Option<String>,
        #[arg(long)]
        r1: Option<String>,
        #[arg(long)]
        r1_iv: Option<String>,
        #[arg(long)]
        ext_device_auth_body: Option<String>,
        #[arg(long)]
        ext_nonce16: Option<String>,
        #[arg(long)]
        ext_tail32: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Parse and validate an SPC v2/v3 message.
    Inspect {
        input: PathBuf,
        #[arg(long)]
        cert: Option<PathBuf>,
        #[arg(long)]
        private_key: Option<PathBuf>,
        #[arg(long)]
        spck: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Build a GUID from an android_id.
    Guid {
        android_id: String,
        #[arg(long)]
        f2: Option<String>,
        #[arg(long)]
        conf2: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Parse a GUID and optionally verify it against an android_id.
    ParseGuid {
        guid: String,
        #[arg(long)]
        android_id: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Build and re-parse a message end to end with a throwaway certificate.
    Selftest {
        #[arg(long)]
        json: bool,
    },
}

fn hex_arg(raw: Option<String>, expected_len: usize, name: &str) -> Result<Option<Vec<u8>>> {
    let Some(r) = raw else { return Ok(None) };
    let trimmed = r.trim();
    let cleaned = trimmed
        .strip_prefix("0x")
        .or_else(|| trimmed.strip_prefix("0X"))
        .unwrap_or(trimmed);
    let data = hex::decode(cleaned)
        .map_err(|e| KotoneError::InvalidInput(format!("{name} must be valid hex: {e}")))?;
    if data.len() != expected_len {
        return Err(KotoneError::InvalidInput(format!(
            "{name} must be {expected_len} bytes ({} hex chars), got {} bytes",
            expected_len * 2,
            data.len()
        )));
    }
    Ok(Some(data))
}

fn parse_uint64(raw: Option<String>, name: &str) -> Result<Option<u64>> {
    let Some(r) = raw else { return Ok(None) };
    let t = r.trim();
    let val = if let Some(h) = t.strip_prefix("0x").or_else(|| t.strip_prefix("0X")) {
        u64::from_str_radix(h, 16)
    } else {
        t.parse::<u64>()
    }
    .map_err(|e| {
        KotoneError::InvalidInput(format!(
            "{name} must fit in an unsigned 64-bit integer, got {r}: {e}"
        ))
    })?;
    Ok(Some(val))
}

fn read_file(path: &PathBuf, what: &str) -> Result<Vec<u8>> {
    if !path.is_file() {
        return Err(KotoneError::InvalidInput(format!(
            "{what} not found: {}",
            path.display()
        )));
    }
    Ok(fs::read(path)?)
}

fn load_pem_private_key(pem_bytes: &[u8]) -> Result<RsaPrivateKey> {
    let pem_str = std::str::from_utf8(pem_bytes)
        .map_err(|e| KotoneError::InvalidInput(format!("Private key PEM is not UTF-8: {e}")))?;
    RsaPrivateKey::from_pkcs8_pem(pem_str)
        .or_else(|_| RsaPrivateKey::from_pkcs1_pem(pem_str))
        .map_err(|e| KotoneError::InvalidInput(format!("Failed to parse RSA private key PEM: {e}")))
}

fn run(cli: Cli) -> Result<i32> {
    match cli.command {
        Commands::Generate {
            cert,
            keyuri,
            output,
            adamid,
            config,
            movieid,
            now,
            seed,
            spck,
            iv,
            r2,
            session_key_r1,
            session_key_r1_integrity,
            sk,
            hu,
            r1,
            r1_iv,
            ext_device_auth_body,
            ext_nonce16,
            ext_tail32,
            json: as_json,
        } => {
            let mut req = SpcRequest::new(read_file(&cert, "Certificate file")?, keyuri);
            req.adam_id = adamid;
            req.movie_id = parse_uint64(movieid, "--movieid")?;
            req.now = now;
            req.seed = seed;
            req.spck = hex_arg(spck, 16, "--spck")?;
            req.data_iv = hex_arg(iv, 16, "--iv")?;
            req.r2 = hex_arg(r2, 21, "--r2")?;
            req.session_key_r1 = hex_arg(session_key_r1, 112, "--session-key-r1")?;
            req.session_key_r1_integrity =
                hex_arg(session_key_r1_integrity, 16, "--session-key-r1-integrity")?;
            req.sk = hex_arg(sk, 16, "--sk")?;
            req.hu = hex_arg(hu, 20, "--hu")?;
            req.r1 = hex_arg(r1, 44, "--r1")?;
            req.r1_iv = hex_arg(r1_iv, 16, "--r1-iv")?;
            req.config = config;
            req.ext_device_auth_body =
                hex_arg(ext_device_auth_body, 80, "--ext-device-auth-body")?;
            req.ext_nonce16 = hex_arg(ext_nonce16, 16, "--ext-nonce16")?;
            req.ext_tail32 = hex_arg(ext_tail32, 32, "--ext-tail32")?;

            let summary = generate_to_file(&req, &output)?;
            if as_json {
                println!("{}", serde_json::to_string_pretty(&summary).unwrap());
                return Ok(0);
            }
            println!(
                "SPC written : {}",
                summary.output.as_deref().unwrap_or_default()
            );
            println!(
                "Total bytes : {} = {} (header) + {} (payload, {} x 16 B)",
                summary.total_len,
                summary.header_len,
                summary.payload_len,
                summary.payload_blocks_16b
            );
            println!(
                "Version/Res : ver={}, reserved={}",
                summary.version, summary.reserved
            );
            println!(
                "CertHash    : {} (leaf index={}, offset={}, len={})",
                summary.cert_hash,
                summary.leaf_cert_index,
                summary.leaf_cert_offset,
                summary.leaf_cert_len
            );
            println!("DataIV      : {}", summary.data_iv);
            println!(
                "MovieID     : {} (valid={})",
                summary.movie_id, summary.movie_id_valid
            );
            println!("R2 / DASk   : {} -> {}", summary.r2_hex, summary.dask_hex);
            println!(
                "TLLV blocks : {} ({} semantic + {} padding)",
                summary.tllv_total_blocks,
                summary.tllv_semantic_blocks,
                summary.tllv_padding_blocks
            );
            println!(
                "Self-checks : container round-trip PASS, R1 integrity PASS, ExtDeviceAuth PASS"
            );
            Ok(0)
        }
        Commands::Inspect {
            input,
            cert,
            private_key,
            spck,
            json: as_json,
        } => {
            let data = read_file(&input, "SPC file")?;
            let cert_der = match cert {
                Some(p) => Some(read_file(&p, "Certificate file")?),
                None => None,
            };
            let priv_key = match private_key {
                Some(p) => Some(load_pem_private_key(&read_file(&p, "Private key")?)?),
                None => None,
            };
            let spck_bytes = hex_arg(spck, 16, "--spck")?;
            let result = inspect_spc(
                &data,
                cert_der.as_deref(),
                spck_bytes.as_deref(),
                priv_key.as_ref(),
            )?;

            if as_json {
                println!("{}", serde_json::to_string_pretty(&result).unwrap());
                return Ok(if result.valid { 0 } else { 1 });
            }
            println!(
                "Total bytes : {} = {} (header) + {} (payload)",
                result.total_len, result.header_len, result.payload_len
            );
            println!(
                "Version/Res : ver={}, reserved={}",
                result.version, result.reserved
            );
            println!("CertHash    : {}", result.cert_hash);
            println!(
                "DataIV      : {}",
                result.data_iv.as_deref().unwrap_or("<unavailable>")
            );
            let failed: Vec<&str> = result
                .checks
                .iter()
                .filter_map(|(k, &ok)| if !ok { Some(k.as_str()) } else { None })
                .collect();
            if failed.is_empty() {
                println!("Checks      : PASS");
            } else {
                println!("Checks      : FAIL -> {}", failed.join(", "));
            }
            if let Some(blocks) = &result.blocks {
                let sem = blocks.iter().filter(|b| b.is_semantic).count();
                println!(
                    "TLLV blocks : {} ({} semantic + {} padding)",
                    blocks.len(),
                    sem,
                    blocks.len() - sem
                );
                for b in blocks {
                    if b.is_semantic {
                        println!(
                            "  {} {:<26} total={:<4} vlen={:<4} value={}",
                            b.tag, b.name, b.total, b.vlen, b.value_hex
                        );
                    }
                }
            } else {
                println!("Payload     : encrypted (supply --private-key or --spck to decrypt)");
            }
            Ok(if result.valid { 0 } else { 1 })
        }
        Commands::Guid {
            android_id,
            f2,
            conf2,
            json: as_json,
        } => {
            let result = build_guid(&android_id, f2.as_deref(), conf2.as_deref())?;
            if as_json {
                let parsed = parse_guid(&result)?;
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({
                        "android_id": android_id,
                        "guid": result,
                        "f1": parsed.f1,
                        "f2": parsed.f2,
                        "f3": parsed.f3,
                        "f4": parsed.f4,
                        "length": result.len(),
                    }))
                    .unwrap()
                );
                return Ok(0);
            }
            println!("{result}");
            Ok(0)
        }
        Commands::ParseGuid {
            guid,
            android_id,
            json: as_json,
        } => {
            let parsed = parse_guid(&guid)?;
            let mut verified = true;
            let mut verdict = None;
            if let Some(aid) = &android_id {
                let v = verify_guid(&guid, aid)?;
                verified = v.valid;
                verdict = Some(v);
            }
            if as_json {
                let mut map = serde_json::Map::new();
                map.insert("F1".into(), json!(parsed.f1));
                map.insert("F2".into(), json!(parsed.f2));
                map.insert("F3".into(), json!(parsed.f3));
                map.insert("F4".into(), json!(parsed.f4));
                map.insert("F5".into(), json!(parsed.f5));
                map.insert("F6".into(), json!(parsed.f6));
                map.insert("length".into(), json!(guid.len()));
                if let Some(v) = &verdict {
                    map.insert("verified".into(), json!(v.valid));
                    map.insert("f1_match".into(), json!(v.f1_match));
                    map.insert("f4_match".into(), json!(v.f4_match));
                }
                println!("{}", serde_json::to_string_pretty(&map).unwrap());
                return Ok(if verified { 0 } else { 1 });
            }
            println!("F1: {}", parsed.f1);
            println!("F2: {}", parsed.f2);
            println!("F3: {}", parsed.f3);
            println!("F4: {}", parsed.f4);
            println!("F5: {}", parsed.f5);
            println!("F6: {}", parsed.f6);
            println!("length: {}", guid.len());
            if let Some(v) = verdict {
                println!("verified: {}", if v.valid { "PASS" } else { "FAIL" });
            }
            Ok(if verified { 0 } else { 1 })
        }
        Commands::Selftest { json: as_json } => {
            struct GetRandomRng;
            impl rsa::rand_core::RngCore for GetRandomRng {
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
                        rsa::rand_core::Error::from(
                            std::num::NonZeroU32::new(e.code().get()).unwrap(),
                        )
                    })
                }
            }
            impl rsa::rand_core::CryptoRng for GetRandomRng {}

            let mut rng = GetRandomRng;
            let key = RsaPrivateKey::new(&mut rng, 2048)
                .map_err(|e| KotoneError::Crypto(format!("RSA keygen failed: {e}")))?;
            let pem = key
                .to_pkcs8_pem(LineEnding::LF)
                .map_err(|e| KotoneError::Crypto(format!("PEM encode failed: {e}")))?;
            let kp = KeyPair::from_pem(&pem)
                .map_err(|e| KotoneError::Crypto(format!("rcgen KeyPair failed: {e}")))?;
            let params = CertificateParams::new(vec!["kotone selftest".to_string()])
                .map_err(|e| KotoneError::Crypto(format!("CertificateParams failed: {e}")))?;
            let cert = params
                .self_signed(&kp)
                .map_err(|e| KotoneError::Crypto(format!("self_signed failed: {e}")))?;
            let cert_der = cert.der().to_vec();

            let mut req = SpcRequest::new(cert_der.clone(), "skd://kotone.selftest/p0/c0");
            req.now = Some(1_700_000_000);
            req.seed = Some(1234);

            let first = generate(&req)?;
            let second = generate(&req)?;
            let parsed = inspect_spc(&first.data, Some(&cert_der), None, Some(&key))?;

            let mut checks = BTreeMap::new();
            checks.insert("container_valid", parsed.valid);
            checks.insert("payload_decrypted", parsed.decrypted);
            checks.insert(
                "deterministic_payload",
                first.data[..24] == second.data[..24]
                    && first.data[280..] == second.data[280..]
                    && first.tllv == second.tllv,
            );
            checks.insert(
                "oaep_salt_randomized",
                first.data[24..280] != second.data[24..280],
            );
            checks.insert(
                "size_conservation",
                parsed.total_len == parsed.header_len + parsed.payload_len,
            );
            checks.insert(
                "semantic_block_count",
                parsed
                    .blocks
                    .as_ref()
                    .map(|b| b.iter().filter(|x| x.is_semantic).count() == 19)
                    .unwrap_or(false),
            );
            checks.insert(
                "guid_f1_known_pair",
                hex::encode(f1("4b83c5e60a33f2d6")?)
                    == "2c3362d531abd4c8b7ad8024e64f1d0a63ca",
            );
            let sample_guid = build_guid("4b83c5e60a33f2d6", None, None)?;
            checks.insert(
                "guid_f2_is_constant",
                sample_guid.split('.').nth(1) == Some(DEFAULT_F2),
            );
            checks.insert("guid_length_111", sample_guid.len() == 111);

            let ok = checks.values().all(|&v| v);
            if as_json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&json!({ "ok": ok, "checks": checks })).unwrap()
                );
            } else {
                println!("kotone selftest: {}", if ok { "PASS" } else { "FAIL" });
                for (name, value) in &checks {
                    println!("  {name:<24} {}", if *value { "PASS" } else { "FAIL" });
                }
                println!("  sample SPC length       {} bytes", first.data.len());
            }
            Ok(if ok { 0 } else { 1 })
        }
    }
}

fn main() {
    let cli = Cli::parse();
    match run(cli) {
        Ok(code) => process::exit(code),
        Err(err) => {
            eprintln!("[ERROR] {err}");
            process::exit(1);
        }
    }
}
