use crate::cenc::ENHANCED_HLS_PREFETCH_KEY;
use crate::traits::{BoxFuture, PlaybackError};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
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
    /// FairPlay SAMPLE-AES decryption template returned by a key wrapper.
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

/// FairPlay key provider backed by the Android Apple Music Client Wrapper.
pub struct WrapperKeyProvider {
    server_url: String,
    abbel_wrapper_endpoint: bool,
    cache: Mutex<HashMap<(String, String), Arc<Template>>>,
}

impl WrapperKeyProvider {
    pub fn new(server_url: impl Into<String>) -> Result<Self, PlaybackError> {
        let raw = server_url.into();
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(PlaybackError::DrmRequired("Wrapper URL is empty".into()));
        }
        let normalized = if trimmed.contains("://") {
            trimmed.to_owned()
        } else {
            format!("http://{trimmed}")
        };
        let parsed = Url::parse(&normalized).map_err(|e| {
            PlaybackError::DrmRequired(format!("invalid wrapper URL '{normalized}': {e}"))
        })?;
        let abbel_wrapper_endpoint = parsed
            .path()
            .trim_end_matches('/')
            .ends_with("/wrapper/key");
        Ok(Self {
            server_url: normalized,
            abbel_wrapper_endpoint,
            cache: Mutex::new(HashMap::new()),
        })
    }

    pub fn server_url(&self) -> &str {
        &self.server_url
    }

    fn build_request_url(&self, adam_id: &str, key_uri: &str) -> Result<String, PlaybackError> {
        let mut url = Url::parse(&self.server_url)
            .map_err(|e| PlaybackError::DrmRequired(format!("invalid wrapper URL: {e}")))?;
        if !url.path().trim_end_matches('/').ends_with("/key") {
            let path = url.path().trim_end_matches('/');
            url.set_path(&format!("{path}/key"));
        }
        url.query_pairs_mut()
            .append_pair("adamId", adam_id)
            .append_pair("uri", key_uri);
        Ok(url.into())
    }

    fn extract_template(&self, body: &str) -> Result<String, PlaybackError> {
        let response: Value = serde_json::from_str(body).map_err(|e| {
            PlaybackError::DrmRequired(format!("invalid wrapper key response: {e}"))
        })?;
        let template = if self.abbel_wrapper_endpoint {
            if response.get("ok").and_then(Value::as_bool) != Some(true) {
                let reason = response
                    .get("error")
                    .or_else(|| response.get("message"))
                    .and_then(Value::as_str)
                    .unwrap_or("key relay rejected the request");
                return Err(PlaybackError::DrmRequired(format!(
                    "Abbel wrapper key relay failed: {reason}"
                )));
            }
            response.get("template").cloned()
        } else {
            if response.get("code").and_then(Value::as_i64) != Some(0) {
                let reason = response
                    .get("msg")
                    .and_then(Value::as_str)
                    .unwrap_or("wrapper rejected the request");
                return Err(PlaybackError::DrmRequired(format!(
                    "Android wrapper key request failed: {reason}"
                )));
            }
            let data = response
                .get("data")
                .and_then(Value::as_object)
                .ok_or_else(|| {
                    PlaybackError::DrmRequired(
                        "Android wrapper key response did not contain template data".into(),
                    )
                })?;
            let fields = ["ctx", "state", "rcx", "rax", "rdx", "r9", "rbp"];
            let template = fields
                .into_iter()
                .filter_map(|field| {
                    data.get(field)
                        .cloned()
                        .map(|value| (field.to_owned(), value))
                })
                .collect::<serde_json::Map<_, _>>();
            Some(Value::Object(template))
        }
        .ok_or_else(|| {
            PlaybackError::DrmRequired("wrapper key response did not contain a template".into())
        })?;
        serde_json::to_string(&template)
            .map_err(|e| PlaybackError::DrmRequired(format!("invalid wrapper template: {e}")))
    }
}

impl FairPlayKeyProvider for WrapperKeyProvider {
    fn name(&self) -> &str {
        "android-apple-music-client-wrapper"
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
                "Wrapper provider produces a FairPlay template rather than a raw AES-128 key"
                    .into(),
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

            let url = if self.abbel_wrapper_endpoint {
                self.server_url.clone()
            } else {
                self.build_request_url(&req.adam_id, &req.key_uri)?
            };
            let request = if self.abbel_wrapper_endpoint {
                http.post(&url)
                    .json(&json!({"adamId": req.adam_id, "uri": req.key_uri}))
            } else {
                http.get(&url)
            };
            let resp = request.send().await.map_err(|e| {
                PlaybackError::DrmRequired(format!("wrapper key request failed: {e}"))
            })?;
            let status = resp.status();
            let body = resp.text().await.map_err(|e| {
                PlaybackError::DrmRequired(format!("wrapper key response read failed: {e}"))
            })?;
            if !status.is_success() {
                return Err(PlaybackError::DrmRequired(format!(
                    "wrapper key endpoint returned HTTP {status}: {body}"
                )));
            }
            let template_json = self.extract_template(&body)?;
            let tmpl = template_from_json(&template_json).map_err(|e| {
                PlaybackError::DrmRequired(format!("invalid Temari JSON template: {e}"))
            })?;
            let arc = Arc::new(tmpl);
            if let Ok(mut guard) = self.cache.lock() {
                if guard.len() >= 128 && !guard.contains_key(&cache_key) {
                    if let Some(evict_key) = guard.keys().next().cloned() {
                        guard.remove(&evict_key);
                    }
                }
                guard.insert(cache_key, Arc::clone(&arc));
            }
            Ok(FairPlayDecryptionMaterial::TemariTemplate(arc))
        })
    }
}

pub struct FairPlayCdmManager {
    provider: Mutex<Option<Arc<dyn FairPlayKeyProvider>>>,
}

fn env_wrapper_provider() -> Option<Arc<dyn FairPlayKeyProvider>> {
    std::env::var("AMUSEIC_WRAPPER_URL")
        .ok()
        .or_else(|| std::env::var("AMUSEIC_TEMARI_SERVER").ok())
        .or_else(|| std::env::var("TEMARI_SERVER").ok())
        .filter(|s| !s.trim().is_empty())
        .and_then(|url| WrapperKeyProvider::new(url).ok())
        .map(|p| Arc::new(p) as Arc<dyn FairPlayKeyProvider>)
}

impl Default for FairPlayCdmManager {
    fn default() -> Self {
        Self::new()
    }
}

impl FairPlayCdmManager {
    pub fn new() -> Self {
        Self {
            provider: Mutex::new(env_wrapper_provider()),
        }
    }

    pub fn set_provider(&self, provider: Option<Arc<dyn FairPlayKeyProvider>>) {
        if let Ok(mut g) = self.provider.lock() {
            *g = provider;
        }
    }

    pub fn set_wrapper_url(&self, wrapper_url: Option<&str>) -> Result<(), PlaybackError> {
        match wrapper_url.map(str::trim).filter(|s| !s.is_empty()) {
            Some(url) => {
                let provider = Arc::new(WrapperKeyProvider::new(url)?);
                self.set_provider(Some(provider));
                Ok(())
            }
            None => {
                self.set_provider(env_wrapper_provider());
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
    fn wrapper_provider_normalizes_and_builds_key_url() {
        assert!(WrapperKeyProvider::new("   ").is_err());
        let p = WrapperKeyProvider::new("127.0.0.1:12340").expect("valid host:port");
        assert_eq!(p.server_url(), "http://127.0.0.1:12340");
        let req_url = p
            .build_request_url("1720704575", "skd://itunes.apple.com/p683167073/c23")
            .expect("build request url");
        assert_eq!(
            req_url,
            "http://127.0.0.1:12340/key?adamId=1720704575&uri=skd%3A%2F%2Fitunes.apple.com%2Fp683167073%2Fc23"
        );
        let abbel = WrapperKeyProvider::new("http://127.0.0.1:12340/wrapper/key")
            .expect("valid Abbel wrapper URL");
        assert!(abbel.abbel_wrapper_endpoint);
        assert_eq!(abbel.server_url(), "http://127.0.0.1:12340/wrapper/key");
    }

    #[tokio::test]
    async fn wrapper_provider_fetches_caches_and_handles_prefetch() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_srv = Arc::clone(&hits);
        let template: Value =
            serde_json::from_str(&sample_temari_json()).expect("sample template JSON");
        let body = json!({
            "code": 0,
            "msg": "SUCCESS",
            "data": {
                "adamId": "1720704575",
                "keyUri": "skd://itunes.apple.com/p683167073/c23",
                "contentKey": "not-used-by-template-decryption",
                "ctx": template["ctx"],
                "state": template["state"],
                "rcx": template["rcx"],
                "rax": template["rax"],
                "rdx": template["rdx"],
                "r9": template["r9"],
                "rbp": template["rbp"]
            }
        })
        .to_string();

        let server = tokio::spawn(async move {
            while let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 1024];
                let count = sock.read(&mut buf).await.expect("read request");
                let request = String::from_utf8_lossy(&buf[..count]);
                assert!(request.starts_with(
                    "GET /key?adamId=1720704575&uri=skd%3A%2F%2Fitunes.apple.com%2Fp683167073%2Fc23 HTTP/1.1\r\n"
                ));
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
        mgr.set_wrapper_url(Some(&format!("http://{addr}")))
            .expect("set wrapper URL");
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

    #[tokio::test]
    async fn wrapper_provider_keeps_abbel_relay_compatibility() {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let addr = listener.local_addr().expect("addr");
        let template = sample_temari_json();
        let body = format!(r#"{{"ok":true,"template":{template}}}"#);

        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.expect("accept");
            let mut request = Vec::new();
            let mut chunk = [0u8; 1024];
            loop {
                let count = socket.read(&mut chunk).await.expect("read request");
                if count == 0 {
                    break;
                }
                request.extend_from_slice(&chunk[..count]);
                if let Some(header_end) = request.windows(4).position(|w| w == b"\r\n\r\n") {
                    let headers = String::from_utf8_lossy(&request[..header_end]);
                    let content_length = headers
                        .lines()
                        .find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        })
                        .expect("content length");
                    if request.len() >= header_end + 4 + content_length {
                        break;
                    }
                }
            }

            let request_text = String::from_utf8(request).expect("UTF-8 request");
            assert!(request_text.starts_with("POST /wrapper/key HTTP/1.1\r\n"));
            let (_, request_body) = request_text.split_once("\r\n\r\n").expect("body");
            let parsed: Value = serde_json::from_str(request_body).expect("JSON request body");
            assert_eq!(parsed["adamId"], "1720704575");
            assert_eq!(parsed["uri"], "skd://itunes.apple.com/p683167073/c23");

            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                body.len(),
                body
            );
            socket
                .write_all(response.as_bytes())
                .await
                .expect("write response");
        });

        let provider = WrapperKeyProvider::new(format!("http://{addr}/wrapper/key"))
            .expect("valid Abbel wrapper URL");
        let req = FairPlayKeyRequest {
            key_uri: "skd://itunes.apple.com/p683167073/c23".to_owned(),
            adam_id: "1720704575".to_owned(),
            is_library: false,
            is_prefetch: false,
            key_server_url: String::new(),
            cert_url: String::new(),
            bearer_token: None,
            user_token: None,
        };
        let material = provider
            .acquire_decryption_material(&Client::new(), &req)
            .await
            .expect("acquire Abbel template");
        assert!(matches!(
            material,
            FairPlayDecryptionMaterial::TemariTemplate(_)
        ));
        server.await.expect("Abbel test server");
    }
}
