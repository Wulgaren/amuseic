use crate::traits::{BoxFuture, PlaybackError};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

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

pub trait FairPlayKeyProvider: Send + Sync {
    fn name(&self) -> &str;

    fn acquire_content_key<'a>(
        &'a self,
        http: &'a Client,
        req: &'a FairPlayKeyRequest,
    ) -> BoxFuture<'a, Result<[u8; 16], PlaybackError>>;
}

#[derive(Default)]
pub struct FairPlayCdmManager {
    provider: Mutex<Option<Arc<dyn FairPlayKeyProvider>>>,
}

impl FairPlayCdmManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set_provider(&self, provider: Option<Arc<dyn FairPlayKeyProvider>>) {
        if let Ok(mut g) = self.provider.lock() {
            *g = provider;
        }
    }

    pub fn is_loaded(&self) -> bool {
        self.provider.lock().map(|g| g.is_some()).unwrap_or(false)
    }

    pub fn provider(&self) -> Option<Arc<dyn FairPlayKeyProvider>> {
        self.provider.lock().ok().and_then(|g| g.clone())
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
            let key = provider.acquire_content_key(http, &req).await?;
            out.insert(uri.clone(), key);
        }
        Ok(out)
    }
}
