use reqwest::Client;
use std::time::Duration;

/// AirPlay HTTP media playback client (`/play`, `/rate`, `/stop`).
/// Works with Apple TV, AirPlay media receivers, Kodi, and smart TVs that
/// accept standard AirPlay HTTP URL playback.
pub struct AirPlaySession {
    http: Client,
    base_url: String,
    session_id: String,
}

impl AirPlaySession {
    pub async fn connect_and_load(
        http: Client,
        host: &str,
        port: u16,
        stream_url: &str,
    ) -> Result<Self, String> {
        let base_url = format!("http://{host}:{port}");
        let session_id = format!(
            "amuseic-{:x}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(1)
        );
        let session = Self {
            http,
            base_url,
            session_id,
        };
        session.load_media(stream_url).await?;
        Ok(session)
    }

    pub async fn load_media(&self, stream_url: &str) -> Result<(), String> {
        let body = format!("Content-Location: {stream_url}\nStart-Position: 0.0\n");
        let resp = tokio::time::timeout(
            Duration::from_secs(6),
            self.http
                .post(format!("{}/play", self.base_url))
                .header("User-Agent", "MediaControl/1.0")
                .header("Content-Type", "text/parameters")
                .header("X-Apple-Session-ID", &self.session_id)
                .body(body)
                .send(),
        )
        .await
        .map_err(|_| "Timed out connecting to AirPlay receiver".to_owned())?
        .map_err(|e| format!("AirPlay connection error: {e}"))?;

        let status = resp.status();
        if status.as_u16() == 401 || status.as_u16() == 403 {
            return Err(
                "This AirPlay 2 receiver requires HomeKit/PIN pairing; use macOS system AirPlay output or a Chromecast/DLNA receiver.".to_owned(),
            );
        }
        if !status.is_success() {
            return Err(format!("AirPlay receiver returned HTTP {status}"));
        }
        Ok(())
    }

    pub async fn set_playing(&self, playing: bool) -> Result<(), String> {
        let rate = if playing { "1.000000" } else { "0.000000" };
        let _ = tokio::time::timeout(
            Duration::from_secs(4),
            self.http
                .post(format!("{}/rate?value={rate}", self.base_url))
                .header("User-Agent", "MediaControl/1.0")
                .header("X-Apple-Session-ID", &self.session_id)
                .send(),
        )
        .await;
        Ok(())
    }

    pub async fn seek(&self, position_ms: u64) -> Result<(), String> {
        let secs = (position_ms as f64) / 1000.0;
        let _ = tokio::time::timeout(
            Duration::from_secs(4),
            self.http
                .post(format!("{}/scrub?position={secs:.3}", self.base_url))
                .header("User-Agent", "MediaControl/1.0")
                .header("X-Apple-Session-ID", &self.session_id)
                .send(),
        )
        .await;
        Ok(())
    }

    pub async fn disconnect(&self) {
        let _ = tokio::time::timeout(
            Duration::from_secs(3),
            self.http
                .post(format!("{}/stop", self.base_url))
                .header("User-Agent", "MediaControl/1.0")
                .header("X-Apple-Session-ID", &self.session_id)
                .send(),
        )
        .await;
    }
}
