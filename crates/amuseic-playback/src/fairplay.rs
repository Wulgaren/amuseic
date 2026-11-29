use crate::cenc::ENHANCED_HLS_PREFETCH_KEY;
use crate::traits::{BoxFuture, PlaybackError};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex};
use temari::rounds::Template;
use temari::template::template_from_json;
use url::Url;

pub const DEFAULT_APPLE_FPS_URL: &str =
    "https://play.itunes.apple.com/WebObjects/MZPlay.woa/music/fps";

pub const DEFAULT_APPLE_FPS_CERT_URL: &str = "https://s.mzstatic.com/skdtool_2021_certbundle.bin";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FairPlayProtocol {
    Simplified,
    Legacy,
}

#[derive(Debug, Clone)]
pub struct FairPlayKeyRequest {
    pub key_uri: String,
    pub adam_id: String,
    pub is_library: bool,
    pub is_prefetch: bool,
    pub key_server_url: String,
    pub cert_url: String,
    pub bearer_token: Option<String>,
    pub user_token: Option<String>,
}

#[derive(Clone)]
pub enum FairPlayDecryptionMaterial {
    /// Raw 16-byte AES-128 content key.
    ContentKey([u8; 16]),
    /// Temari FairPlay SAMPLE-AES decryption template (from a 40020-style key server).
    TemariTemplate(Arc<Template>),
}

impl fmt::Debug for FairPlayDecryptionMaterial {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContentKey(_) => f.debug_tuple("ContentKey").field(&"<16 bytes>").finish(),
            Self::TemariTemplate(_) => f.debug_tuple("TemariTemplate").field(&"<Template>").finish(),
        }
    }
}

pub trait FairPlayKeyProvider: Send + Sync {
    fn name(&self) -> &str;

    fn acquire_content_key<'a>(
        &'a self,
        http: &'a Client,
        req: &'a FairPlayKeyRequest,
    ) -> BoxFuture<'a, Result<[u8; 16], PlaybackError>>;

    fn acquire_decryption_material<'a>(
        &'a self,
        http: &'a Client,
        req: &'a FairPlayKeyRequest,
    ) -> BoxFuture<'a, Result<FairPlayDecryptionMaterial, PlaybackError>> {
        Box::pin(async move {
            let key = self.acquire_content_key(http, req).await?;
            Ok(FairPlayDecryptionMaterial::ContentKey(key))
        })
    }
}

/// FairPlay key provider backed by a 40020-style Temari JSON key server.
///
/// The provider fetches `{server_url}/?adamId=<id>&uri=<skd_uri>` and parses
/// the returned JSON context into a `temari::rounds::Template` for in-process
/// `SAMPLE-AES` decryption.
pub struct TemariKeyServerProvider {
    server_url: String,
    cache: Mutex<HashMap<(String, String), Arc<Template>>>,
}

impl TemariKeyServerProvider {
    pub fn new(server_url: impl Into<String>) -> Result<Self, PlaybackError> {
        let raw = server_url.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(PlaybackError::DrmRequired(
                "Temari key server URL is empty".into(),
            ));
        }
        let normalized = if trimmed.contains("://") {
            trimmed.to_owned()
        } else {
            format!("http://{trimmed}")
        };
        Url::parse(&normalized).map_err(|e| {
            PlaybackError::DrmRequired(format!("invalid Temari key server URL '{normalized}': {e}"))
        })?;
        Ok(Self {
            server_url: normalized,
            cache: Mutex::new(HashMap::new()),
        })
    }

    pub fn server_url(&self) -> &str {
        &self.server_url
    }

    fn build_request_url(&self, adam_id: &str, key_uri: &str) -> Result<String, PlaybackError> {
        let mut url = Url::parse(&self.server_url).map_err(|e| {
            PlaybackError::DrmRequired(format!("invalid Temari key server URL: {e}"))
        })?;
        url.query_pairs_mut()
            .append_pair("adamId", adam_id)
            .append_pair("uri", key_uri);
        Ok(url.into())
    }
}

impl FairPlayKeyProvider for TemariKeyServerProvider {
    fn name(&self) -> &str {
        "temari-40020"
    }

    fn acquire_content_key<'a>(
        &'a self,
        _http: &'a Client,
        req: &'a FairPlayKeyRequest,
    ) -> BoxFuture<'a, Result<[u8; 16], PlaybackError>> {
        let is_prefetch = req.is_prefetch;
        Box::pin(async move {
            if is_prefetch {
                return Ok(ENHANCED_HLS_PREFETCH_KEY);
            }
            Err(PlaybackError::DrmRequired(
                "Temari provider produces a FairPlay Template rather than a raw AES-128 key".into(),
            ))
        })
    }

    fn acquire_decryption_material<'a>(
        &'a self,
        http: &'a Client,
        req: &'a FairPlayKeyRequest,
    ) -> BoxFuture<'a, Result<FairPlayDecryptionMaterial, PlaybackError>> {
        Box::pin(async move {
            if req.is_prefetch {
                return Ok(FairPlayDecryptionMaterial::ContentKey(
                    ENHANCED_HLS_PREFETCH_KEY,
                ));
            }
            let cache_key = (req.adam_id.clone(), req.key_uri.clone());
            if let Ok(guard) = self.cache.lock() {
                if let Some(cached) = guard.get(&cache_key) {
                    return Ok(FairPlayDecryptionMaterial::TemariTemplate(Arc::clone(
                        cached,
                    )));
                }
            }

            let url = self.build_request_url(&req.adam_id, &req.key_uri)?;
            let resp = http.get(&url).send().await.map_err(|e| {
                PlaybackError::DrmRequired(format!("Temari key server request failed: {e}"))
            })?;
            let status = resp.status();
            let body = resp.text().await.map_err(|e| {
                PlaybackError::DrmRequired(format!("Temari key server read failed: {e}"))
            })?;
            if !status.is_success() {
                return Err(PlaybackError::DrmRequired(format!(
                    "Temari key server returned HTTP {status}: {body}"
                )));
            }
            let tmpl = template_from_json(&body).map_err(|e| {
                PlaybackError::DrmRequired(format!("invalid Temari JSON template: {e}"))
            })?;
            let arc = Arc::new(tmpl);
            if let Ok(mut guard) = self.cache.lock() {
                guard.insert(cache_key, Arc::clone(&arc));
            }
            Ok(FairPlayDecryptionMaterial::TemariTemplate(arc))
        })
    }
}

pub struct FairPlayCdmManager {
    provider: Mutex<Option<Arc<dyn FairPlayKeyProvider>>>,
}

impl Default for FairPlayCdmManager {
    fn default() -> Self {
        Self::new()
    }
}

impl FairPlayCdmManager {
    pub fn new() -> Self {
        let env_provider = std::env::var("AMUSEIC_TEMARI_SERVER")
            .ok()
            .or_else(|| std::env::var("TEMARI_SERVER").ok())
            .filter(|s| !s.trim().is_empty())
            .and_then(|url| TemariKeyServerProvider::new(url).ok())
            .map(|p| Arc::new(p) as Arc<dyn FairPlayKeyProvider>);
        Self {
            provider: Mutex::new(env_provider),
        }
    }

    pub fn set_provider(&self, provider: Option<Arc<dyn FairPlayKeyProvider>>) {
        if let Ok(mut g) = self.provider.lock() {
            *g = provider;
        }
    }

    pub fn set_temari_server(&self, server_url: Option<&str>) -> Result<(), PlaybackError> {
        match server_url.map(str::trim).filter(|s| !s.is_empty()) {
            Some(url) => {
                let provider = Arc::new(TemariKeyServerProvider::new(url)?);
                self.set_provider(Some(provider));
                Ok(())
            }
            None => {
                self.set_provider(None);
                Ok(())
            }
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.provider.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    pub fn provider(&self) -> Option<Arc<dyn FairPlayKeyProvider>> {
        self.provider.lock().ok().and_then(|g| g.clone())
    }

    pub async fn acquire_materials_for_uris(
        &self,
        http: &Client,
        key_uris: &[String],
        adam_id: &str,
        is_library: bool,
        key_server_url: Option<&str>,
        cert_url: Option<&str>,
        bearer_token: Option<&str>,
        user_token: Option<&str>,
    ) -> Result<HashMap<String, FairPlayDecryptionMaterial>, PlaybackError> {
        let Some(provider) = self.provider() else {
            return Err(PlaybackError::DrmRequired(
                "no FairPlay key provider configured".into(),
            ));
        };
        let key_srv = key_server_url
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_APPLE_FPS_URL);
        let cert = cert_url
            .filter(|s| !s.is_empty())
            .unwrap_or(DEFAULT_APPLE_FPS_CERT_URL);

        let mut out = HashMap::new();
        for uri in key_uris {
            let is_prefetch = uri.contains("P000000000");
            let req = FairPlayKeyRequest {
                key_uri: uri.clone(),
                adam_id: if is_prefetch {
                    "0".to_owned()
                } else {
                    adam_id.to_owned()
                },
                is_library: is_library && !is_prefetch,
                is_prefetch,
                key_server_url: key_srv.to_owned(),
                cert_url: cert.to_owned(),
                bearer_token: bearer_token.map(str::to_owned),
                user_token: user_token.map(str::to_owned),
            };
            let material = provider.acquire_decryption_material(http, &req).await?;
            out.insert(uri.clone(), material);
        }
        Ok(out)
    }

    pub async fn acquire_keys_for_uris(
        &self,
        http: &Client,
        key_uris: &[String],
        adam_id: &str,
        is_library: bool,
        key_server_url: Option<&str>,
        cert_url: Option<&str>,
        bearer_token: Option<&str>,
        user_token: Option<&str>,
    ) -> Result<HashMap<String, [u8; 16]>, PlaybackError> {
        let materials = self
            .acquire_materials_for_uris(
                http,
                key_uris,
                adam_id,
                is_library,
                key_server_url,
                cert_url,
                bearer_token,
                user_token,
            )
            .await?;
        let mut out = HashMap::with_capacity(materials.len());
        for (uri, mat) in materials {
            match mat {
                FairPlayDecryptionMaterial::ContentKey(k) => {
                    out.insert(uri, k);
                }
                FairPlayDecryptionMaterial::TemariTemplate(_) => {
                    return Err(PlaybackError::DrmRequired(
                        "FairPlay provider returned a Temari template, not a raw AES-128 key"
                            .into(),
                    ));
                }
            }
        }
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;
    use base64::engine::general_purpose::STANDARD as B64;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    fn sample_temari_json() -> String {
        let ctx = B64.encode(vec![0u8; 0x8000]);
        let state = B64.encode(vec![0u8; 0x2000]);
        format!(
            r#"{{"ctx":"{ctx}","state":"{state}","rcx":"0x1","rax":"0x2","rdx":"0x3","r9":"0x4","rbp":"0x5"}}"#
        )
    }

    #[test]
    fn temari_provider_normalizes_and_builds_query_url() {
        assert!(TemariKeyServerProvider::new("   ").is_err());
        let p = TemariKeyServerProvider::new("127.0.0.1:40020").expect("valid host:port");
        assert_eq!(p.server_url(), "http://127.0.0.1:40020");
        let req_url = p
            .build_request_url("1720704575", "skd://itunes.apple.com/p683167073/c23")
            .expect("build request url");
        assert_eq!(
            req_url,
            "http://127.0.0.1:40020/?adamId=1720704575&uri=skd%3A%2F%2Fitunes.apple.com%2Fp683167073%2Fc23"
        );
    }

    #[tokio::test]
    async fn temari_provider_fetches_caches_and_handles_prefetch() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_srv = Arc::clone(&hits);
        let body = sample_temari_json();

        let server = tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 1024];
                let _ = sock.read(&mut buf).await;
                hits_srv.fetch_add(1, Ordering::SeqCst);
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.shutdown().await;
            }
        });

        let mgr = FairPlayCdmManager::new();
        mgr.set_temari_server(Some(&format!("http://{addr}")))
            .expect("set temari server");
        assert!(mgr.is_loaded());

        let client = Client::new();
        let uris = vec![
            "skd://itunes.apple.com/P000000000/s1/e1".to_owned(),
            "skd://itunes.apple.com/p683167073/c23".to_owned(),
        ];
        let mats = mgr
            .acquire_materials_for_uris(&client, &uris, "1720704575", false, None, None, None, None)
            .await
            .expect("acquire materials");

        assert!(matches!(
            mats.get(&uris[0]),
            Some(FairPlayDecryptionMaterial::ContentKey(k)) if *k == ENHANCED_HLS_PREFETCH_KEY
        ));
        assert!(matches!(
            mats.get(&uris[1]),
            Some(FairPlayDecryptionMaterial::TemariTemplate(_))
        ));
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        // Second call for the same content URI should hit the in-memory template cache.
        let _ = mgr
            .acquire_materials_for_uris(
                &client,
                &[uris[1].clone()],
                "1720704575",
                false,
                None,
                None,
                None,
                None,
            )
            .await
            .expect("cached acquire");
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        server.abort();
    }
}
