//! Runnable example: generate an SPC v2 message with a throwaway certificate and inspect it.

use rcgen::{CertificateParams, KeyPair};
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::RsaPrivateKey;

use kotone::{generate, inspect_spc, SpcRequest};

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
            rsa::rand_core::Error::from(std::num::NonZeroU32::new(e.code().get()).unwrap())
        })
    }
}
impl rsa::rand_core::CryptoRng for GetRandomRng {}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut rng = GetRandomRng;
    let key = RsaPrivateKey::new(&mut rng, 2048)?;
    let pem = key.to_pkcs8_pem(LineEnding::LF)?;
    let kp = KeyPair::from_pem(&pem)?;
    let cert = CertificateParams::new(vec!["kotone demo".to_string()])?.self_signed(&kp)?;
    let cert_der = cert.der().to_vec();

    let mut req = SpcRequest::new(cert_der.clone(), "skd://example.invalid/p1479599888/c6");
    req.adam_id = 1_479_599_888;
    req.now = Some(1_700_000_000);
    req.seed = Some(7);

    let result = generate(&req)?;
    println!(
        "Generated {} bytes ({} semantic TLLV blocks)",
        result.summary.total_len, result.summary.tllv_semantic_blocks
    );

    let parsed = inspect_spc(&result.data, Some(&cert_der), None, Some(&key))?;
    if let Some(blocks) = parsed.blocks {
        for b in blocks.iter().filter(|b| b.is_semantic) {
            println!("  {:<26} total={:<4} vlen={}", b.name, b.total, b.vlen);
        }
    }
    Ok(())
}
