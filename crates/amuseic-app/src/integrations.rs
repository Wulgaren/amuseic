use serde::Deserialize;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DEFAULT_DISCORD_CLIENT_ID: &str = "1576925873909665802";
const LASTFM_API_ROOT: &str = "https://ws.audioscrobbler.com/2.0/";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IntegrationConfig {
    #[serde(default)]
    pub discord_rpc_enabled: bool,
    #[serde(default)]
    pub discord_client_id: String,
    #[serde(default = "default_details_fmt")]
    pub discord_details_format: String,
    #[serde(default = "default_state_fmt")]
    pub discord_state_format: String,
    #[serde(default = "default_large_text_fmt")]
    pub discord_large_text_format: String,
    #[serde(default = "default_true")]
    pub discord_show_timestamps: bool,
    #[serde(default = "default_true")]
    pub discord_show_artwork: bool,
    #[serde(default)]
    pub discord_show_when_paused: bool,
    #[serde(default = "default_true")]
    pub discord_show_button: bool,
    #[serde(default = "default_activity_type")]
    pub discord_activity_type: u8,

    #[serde(default)]
    pub lastfm_enabled: bool,
    #[serde(default)]
    pub lastfm_api_key: String,
    #[serde(default)]
    pub lastfm_api_secret: String,
    #[serde(default)]
    pub lastfm_session_key: String,
    #[serde(default)]
    pub lastfm_username: String,
    #[serde(default = "default_scrobble_percent")]
    pub lastfm_scrobble_percent: u32,
    #[serde(default, alias = "temariServerUrl")]
    pub wrapper_url: String,
}

fn default_details_fmt() -> String {
    "{title}".to_owned()
}
fn default_state_fmt() -> String {
    "{artist}".to_owned()
}
fn default_large_text_fmt() -> String {
    "{album}".to_owned()
}
fn default_true() -> bool {
    true
}
fn default_activity_type() -> u8 {
    2 // Listening
}
fn default_scrobble_percent() -> u32 {
    50
}

impl Default for IntegrationConfig {
    fn default() -> Self {
        Self {
            discord_rpc_enabled: false,
            discord_client_id: String::new(),
            discord_details_format: default_details_fmt(),
            discord_state_format: default_state_fmt(),
            discord_large_text_format: default_large_text_fmt(),
            discord_show_timestamps: true,
            discord_show_artwork: true,
            discord_show_when_paused: false,
            discord_show_button: true,
            discord_activity_type: 2,
            lastfm_enabled: false,
            lastfm_api_key: String::new(),
            lastfm_api_secret: String::new(),
            lastfm_session_key: String::new(),
            lastfm_username: String::new(),
            lastfm_scrobble_percent: 50,
            wrapper_url: String::new(),
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct TrackSnapshot {
    pub has_track: bool,
    pub is_playing: bool,
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub artwork_url: String,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub storefront: String,
}

#[derive(Default)]
struct DiscordState {
    connected_client_id: String,
    last_track_id: String,
    last_is_playing: bool,
    last_sent_start_epoch: i64,
    last_config_hash: u64,
    last_connect_fail_epoch: u64,
    #[cfg(unix)]
    stream: Option<std::os::unix::net::UnixStream>,
    #[cfg(windows)]
    pipe: Option<std::fs::File>,
}

#[derive(Default)]
struct LastFmTrackState {
    track_key: String,
    started_unix: u64,
    now_playing_sent: bool,
    scrobbled: bool,
}

pub struct IntegrationManager {
    config: Mutex<IntegrationConfig>,
    last_track: Mutex<TrackSnapshot>,
    discord: Mutex<DiscordState>,
    lastfm_track: Mutex<LastFmTrackState>,
    /// Cover lookups keyed by artist and album; `None` caches a miss.
    cover_cache: Mutex<HashMap<String, Option<String>>>,
    http: reqwest::Client,
}

static MANAGER: OnceLock<Arc<IntegrationManager>> = OnceLock::new();

pub fn shared_integrations() -> &'static Arc<IntegrationManager> {
    MANAGER.get_or_init(|| {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .user_agent("AMuseic/0.1")
            .build()
            .unwrap_or_default();
        Arc::new(IntegrationManager {
            config: Mutex::new(IntegrationConfig::default()),
            last_track: Mutex::new(TrackSnapshot::default()),
            discord: Mutex::new(DiscordState::default()),
            lastfm_track: Mutex::new(LastFmTrackState::default()),
            cover_cache: Mutex::new(HashMap::new()),
            http,
        })
    })
}

/// Apple Music button for a catalog track. Library uploads (`i.` IDs) have no
/// catalog page, so they get no button.
fn discord_button_url(track: &TrackSnapshot) -> Option<String> {
    let id = track.track_id.trim();
    if id.is_empty() || id.starts_with("i.") {
        return None;
    }
    let sf = if track.storefront.is_empty() {
        "us"
    } else {
        track.storefront.as_str()
    };
    Some(format!("https://music.apple.com/{sf}/song/{id}"))
}

/// Artwork URL Discord accepts as `large_image`. Discord rejects the whole
/// activity when the URL is over 300 characters, so longer URLs are dropped.
fn discord_artwork_url(url: &str) -> Option<&str> {
    (url.starts_with("http") && url.len() <= 300).then_some(url)
}

/// Lucene query for the MusicBrainz release search. Escapes `"` and `\\` so a
/// name cannot end the phrase early.
fn musicbrainz_query(artist: &str, album: &str) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    format!("release:\"{}\" AND artist:\"{}\"", esc(album), esc(artist))
}

/// Release ID of the first MusicBrainz search hit, only when MusicBrainz scores it 90 or more.
fn musicbrainz_release_id(search: &Value) -> Option<String> {
    let best = search.get("releases")?.get(0)?;
    if best.get("score")?.as_u64()? < 90 {
        return None;
    }
    best.get("id")?.as_str().map(str::to_owned)
}

/// 500px front-cover URL from a Cover Art Archive release listing.
fn cover_art_url(release_id: &str, cover: &Value) -> Option<String> {
    let front = cover.get("images")?.as_array()?.iter().find(|img| {
        img.get("front").and_then(Value::as_bool) == Some(true)
    })?;
    let image_id = front.get("id")?.as_u64()?;
    Some(format!(
        "https://coverartarchive.org/release/{release_id}/{image_id}-500.jpg"
    ))
}

/// Returns the error payload when a Discord IPC reply body is an `ERROR` event.
fn discord_reply_error(body: &[u8]) -> Option<String> {
    let reply: Value = serde_json::from_slice(body).ok()?;
    if reply.get("evt").and_then(Value::as_str) != Some("ERROR") {
        return None;
    }
    let data = reply.get("data").cloned().unwrap_or(Value::Null);
    Some(data.to_string())
}

/// Reads the single reply frame Discord sends after a command and logs any error.
fn drain_reply<R: Read>(reader: &mut R) {
    let mut hdr = [0u8; 8];
    if reader.read_exact(&mut hdr).is_err() {
        return;
    }
    let len = u32::from_le_bytes([hdr[4], hdr[5], hdr[6], hdr[7]]) as usize;
    if len == 0 || len >= 65_536 {
        return;
    }
    let mut body = vec![0u8; len];
    if reader.read_exact(&mut body).is_err() {
        return;
    }
    if let Some(err) = discord_reply_error(&body) {
        eprintln!("[amuseic-discord] Discord rejected activity: {err}");
    }
}

fn unix_now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn format_template(tpl: &str, track: &TrackSnapshot) -> String {
    let out = tpl
        .replace("{title}", track.title.trim())
        .replace("{artist}", track.artist.trim())
        .replace("{album}", track.album.trim());
    let cleaned = out.trim();
    // Avoid dangling separators when album/artist is empty
    let cleaned = cleaned
        .trim_end_matches(" —")
        .trim_end_matches(" -")
        .trim_start_matches("— ")
        .trim_start_matches("- ")
        .trim();
    if cleaned.chars().count() > 128 {
        cleaned.chars().take(125).collect::<String>() + "..."
    } else {
        cleaned.to_owned()
    }
}

fn config_fingerprint(cfg: &IntegrationConfig) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    cfg.discord_rpc_enabled.hash(&mut h);
    cfg.discord_client_id.hash(&mut h);
    cfg.discord_details_format.hash(&mut h);
    cfg.discord_state_format.hash(&mut h);
    cfg.discord_large_text_format.hash(&mut h);
    cfg.discord_show_timestamps.hash(&mut h);
    cfg.discord_show_artwork.hash(&mut h);
    cfg.discord_show_when_paused.hash(&mut h);
    cfg.discord_show_button.hash(&mut h);
    cfg.discord_activity_type.hash(&mut h);
    h.finish()
}

// ---------------------------------------------------------------------------
// Discord IPC (pure Rust, zero external crates)
// ---------------------------------------------------------------------------

impl DiscordState {
    fn disconnect(&mut self) {
        #[cfg(unix)]
        {
            self.stream = None;
        }
        #[cfg(windows)]
        {
            self.pipe = None;
        }
        self.connected_client_id.clear();
    }

    fn is_connected(&self, client_id: &str) -> bool {
        if self.connected_client_id != client_id {
            return false;
        }
        #[cfg(unix)]
        {
            self.stream.is_some()
        }
        #[cfg(windows)]
        {
            self.pipe.is_some()
        }
        #[cfg(not(any(unix, windows)))]
        {
            false
        }
    }

    fn write_frame(&mut self, opcode: u32, payload: &Value) -> std::io::Result<()> {
        let body = serde_json::to_vec(payload)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        let mut buf = Vec::with_capacity(8 + body.len());
        buf.extend_from_slice(&opcode.to_le_bytes());
        buf.extend_from_slice(&(body.len() as u32).to_le_bytes());
        buf.extend_from_slice(&body);

        #[cfg(unix)]
        if let Some(s) = self.stream.as_mut() {
            s.write_all(&buf)?;
            s.flush()?;
            drain_reply(s);
            return Ok(());
        }

        #[cfg(windows)]
        if let Some(p) = self.pipe.as_mut() {
            p.write_all(&buf)?;
            p.flush()?;
            drain_reply(p);
            return Ok(());
        }

        Err(std::io::Error::new(
            std::io::ErrorKind::NotConnected,
            "Discord IPC not connected",
        ))
    }

    fn connect(&mut self, client_id: &str) -> Result<(), String> {
        self.disconnect();

        #[cfg(unix)]
        {
            let mut dirs = Vec::new();
            for var in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
                if let Ok(v) = std::env::var(var) {
                    if !v.trim().is_empty() {
                        dirs.push(v);
                    }
                }
            }
            dirs.push("/tmp".to_owned());

            let mut found = None;
            'outer: for dir in &dirs {
                let base = dir.trim_end_matches('/');
                for sub in [
                    "",
                    "/app/com.discordapp.Discord",
                    "/snap.discord",
                    "/app/com.discordapp.DiscordCanary",
                ] {
                    for idx in 0..10 {
                        let path = format!("{base}{sub}/discord-ipc-{idx}");
                        if let Ok(stream) = std::os::unix::net::UnixStream::connect(&path) {
                            let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
                            let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));
                            found = Some(stream);
                            break 'outer;
                        }
                    }
                }
            }

            let Some(stream) = found else {
                return Err("Discord not running".to_owned());
            };
            self.stream = Some(stream);
        }

        #[cfg(windows)]
        {
            let mut found = None;
            for idx in 0..10 {
                let path = format!(r"\\.\pipe\discord-ipc-{idx}");
                if let Ok(file) = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .open(&path)
                {
                    found = Some(file);
                    break;
                }
            }
            let Some(file) = found else {
                return Err("Discord not running".to_owned());
            };
            self.pipe = Some(file);
        }

        let handshake = json!({
            "v": 1,
            "client_id": client_id,
        });
        if let Err(e) = self.write_frame(0, &handshake) {
            self.disconnect();
            return Err(format!("Discord handshake failed: {e}"));
        }
        self.connected_client_id = client_id.to_owned();
        Ok(())
    }
}

impl IntegrationManager {
    pub fn update_config(&self, cfg: IntegrationConfig) -> (String, String) {
        let prev_discord_enabled = self
            .config
            .lock()
            .map(|c| c.discord_rpc_enabled)
            .unwrap_or(false);
        if let Ok(mut guard) = self.config.lock() {
            *guard = cfg.clone();
        }
        let discord_status = if !cfg.discord_rpc_enabled {
            if prev_discord_enabled {
                self.clear_discord_activity();
            }
            "Disabled".to_owned()
        } else {
            let snap = self.last_track.lock().map(|t| t.clone()).unwrap_or_default();
            self.sync_discord_now(&cfg, &snap, true)
        };
        let lastfm_status = if !cfg.lastfm_enabled {
            "Disabled".to_owned()
        } else if cfg.lastfm_session_key.trim().is_empty() {
            "Not connected".to_owned()
        } else if !cfg.lastfm_username.trim().is_empty() {
            format!("Connected as {}", cfg.lastfm_username.trim())
        } else {
            "Connected".to_owned()
        };
        (discord_status, lastfm_status)
    }

    fn clear_discord_activity(&self) {
        if let Ok(mut st) = self.discord.lock() {
            let payload = json!({
                "cmd": "SET_ACTIVITY",
                "args": {
                    "pid": std::process::id(),
                    "activity": Value::Null,
                },
                "nonce": format!("amuseic-clear-{}", unix_now_secs()),
            });
            let _ = st.write_frame(1, &payload);
            st.disconnect();
            st.last_track_id.clear();
            st.last_is_playing = false;
            st.last_sent_start_epoch = 0;
        }
    }

    fn sync_discord_now(
        &self,
        cfg: &IntegrationConfig,
        track: &TrackSnapshot,
        force: bool,
    ) -> String {
        if !cfg.discord_rpc_enabled {
            return "Disabled".to_owned();
        }

        let client_id = if cfg.discord_client_id.trim().is_empty() {
            DEFAULT_DISCORD_CLIENT_ID
        } else {
            cfg.discord_client_id.trim()
        };
        let fp = config_fingerprint(cfg);

        let Ok(mut st) = self.discord.lock() else {
            return "Discord busy".to_owned();
        };

        let should_show =
            track.has_track && !track.title.trim().is_empty() && (track.is_playing || cfg.discord_show_when_paused);

        if !should_show {
            if st.is_connected(client_id) && (!st.last_track_id.is_empty() || force) {
                let payload = json!({
                    "cmd": "SET_ACTIVITY",
                    "args": {
                        "pid": std::process::id(),
                        "activity": Value::Null,
                    },
                    "nonce": format!("amuseic-idle-{}", unix_now_secs()),
                });
                let _ = st.write_frame(1, &payload);
                st.last_track_id.clear();
                st.last_is_playing = false;
                st.last_sent_start_epoch = 0;
                st.last_config_hash = fp;
            }
            return if st.is_connected(client_id) {
                "Connected (Idle)".to_owned()
            } else {
                "Waiting for playback".to_owned()
            };
        }

        let now_sec = unix_now_secs() as i64;
        let pos_sec = (track.position_ms / 1000) as i64;
        let dur_sec = (track.duration_ms / 1000) as i64;
        let start_epoch = now_sec.saturating_sub(pos_sec);

        let same_track = st.last_track_id == track.track_id;
        let same_play = st.last_is_playing == track.is_playing;
        let same_cfg = st.last_config_hash == fp;
        let small_drift = (start_epoch - st.last_sent_start_epoch).abs() <= 3;

        if !force && st.is_connected(client_id) && same_track && same_play && same_cfg && small_drift {
            return "Connected".to_owned();
        }

        if !st.is_connected(client_id) {
            let now_u64 = unix_now_secs();
            if !force && st.last_connect_fail_epoch > 0 && now_u64.saturating_sub(st.last_connect_fail_epoch) < 8 {
                return "Discord not running".to_owned();
            }
            if let Err(err) = st.connect(client_id) {
                st.last_connect_fail_epoch = now_u64;
                return err;
            }
            st.last_connect_fail_epoch = 0;
        }

        let details = format_template(&cfg.discord_details_format, track);
        let state = format_template(&cfg.discord_state_format, track);
        let large_text = format_template(&cfg.discord_large_text_format, track);

        let mut activity = serde_json::Map::new();
        activity.insert("type".into(), json!(cfg.discord_activity_type));
        if !details.is_empty() {
            activity.insert("details".into(), json!(details));
        }
        if !state.is_empty() {
            activity.insert("state".into(), json!(state));
        }
        if cfg.discord_show_timestamps && track.is_playing && dur_sec > 0 {
            let end_epoch = start_epoch + dur_sec;
            activity.insert(
                "timestamps".into(),
                json!({
                    "start": start_epoch,
                    "end": end_epoch,
                }),
            );
        }
        if cfg.discord_show_artwork {
            if let Some(artwork) = discord_artwork_url(&track.artwork_url) {
                let mut assets = serde_json::Map::new();
                assets.insert("large_image".into(), json!(artwork));
                if !large_text.is_empty() {
                    assets.insert("large_text".into(), json!(large_text));
                }
                activity.insert("assets".into(), Value::Object(assets));
            }
        }
        if cfg.discord_show_button {
            if let Some(url) = discord_button_url(track) {
                activity.insert(
                    "buttons".into(),
                    json!([{
                        "label": "Listen on Apple Music",
                        "url": url,
                    }]),
                );
            }
        }

        let frame = json!({
            "cmd": "SET_ACTIVITY",
            "args": {
                "pid": std::process::id(),
                "activity": Value::Object(activity),
            },
            "nonce": format!("amuseic-{}", unix_now_secs()),
        });

        if let Err(e) = st.write_frame(1, &frame) {
            st.disconnect();
            return format!("Disconnected ({e})");
        }

        st.last_track_id = track.track_id.clone();
        st.last_is_playing = track.is_playing;
        st.last_sent_start_epoch = start_epoch;
        st.last_config_hash = fp;
        "Connected".to_owned()
    }

    pub async fn on_playback_tick(&self, track: TrackSnapshot) -> (Option<String>, Option<String>) {
        if let Ok(mut guard) = self.last_track.lock() {
            *guard = track.clone();
        }
        let cfg = self.config.lock().map(|c| c.clone()).unwrap_or_default();

        let discord_status = if cfg.discord_rpc_enabled {
            let mgr = Arc::clone(shared_integrations());
            let cfg_c = cfg.clone();
            let mut track_c = track.clone();
            if cfg.discord_show_artwork && discord_artwork_url(&track.artwork_url).is_none() {
                track_c.artwork_url = self
                    .musicbrainz_cover(&track.artist, &track.album)
                    .await
                    .unwrap_or_default();
            }
            tokio::task::spawn_blocking(move || mgr.sync_discord_now(&cfg_c, &track_c, false))
                .await
                .ok()
        } else {
            None
        };

        let lastfm_status = if cfg.lastfm_enabled
            && !cfg.lastfm_api_key.trim().is_empty()
            && !cfg.lastfm_api_secret.trim().is_empty()
            && !cfg.lastfm_session_key.trim().is_empty()
            && track.has_track
            && !track.title.trim().is_empty()
            && !track.artist.trim().is_empty()
        {
            self.process_lastfm_tick(&cfg, &track).await
        } else {
            None
        };

        (discord_status, lastfm_status)
    }

    /// Cover for a track whose own artwork Discord cannot show (library uploads),
    /// found on MusicBrainz and cached per artist and album, misses included.
    async fn musicbrainz_cover(&self, artist: &str, album: &str) -> Option<String> {
        if album.trim().is_empty() {
            return None;
        }
        let key = format!("{artist}\u{1f}{album}");
        if let Some(hit) = self.cover_cache.lock().ok().and_then(|c| c.get(&key).cloned()) {
            return hit;
        }
        let found = self.fetch_musicbrainz_cover(artist, album).await;
        if let Ok(mut cache) = self.cover_cache.lock() {
            cache.insert(key, found.clone());
        }
        found
    }

    async fn fetch_musicbrainz_cover(&self, artist: &str, album: &str) -> Option<String> {
        let query = musicbrainz_query(artist, album);
        let search: Value = self
            .http
            .get("https://musicbrainz.org/ws/2/release/")
            .query(&[("query", query.as_str()), ("fmt", "json"), ("limit", "1")])
            .send()
            .await
            .ok()?
            .json()
            .await
            .ok()?;
        let release_id = musicbrainz_release_id(&search)?;
        let cover: Value = self
            .http
            .get(format!("https://coverartarchive.org/release/{release_id}"))
            .send()
            .await
            .ok()?
            .json()
            .await
            .ok()?;
        cover_art_url(&release_id, &cover)
    }

    async fn process_lastfm_tick(
        &self,
        cfg: &IntegrationConfig,
        track: &TrackSnapshot,
    ) -> Option<String> {
        let track_key = format!("{}::{}::{}", track.track_id, track.title, track.artist);
        let (send_np, send_scrobble, started_ts) = {
            let Ok(mut st) = self.lastfm_track.lock() else {
                return None;
            };
            if st.track_key != track_key {
                st.track_key = track_key;
                st.started_unix = unix_now_secs();
                st.now_playing_sent = false;
                st.scrobbled = false;
            }
            let do_np = track.is_playing && !st.now_playing_sent;
            if do_np {
                st.now_playing_sent = true;
            }
            let pct = cfg.lastfm_scrobble_percent.clamp(25, 95) as u64;
            let threshold_ms = if track.duration_ms >= 30_000 {
                ((track.duration_ms * pct) / 100).min(240_000)
            } else {
                u64::MAX
            };
            let do_scrobble = track.is_playing && !st.scrobbled && track.position_ms >= threshold_ms;
            if do_scrobble {
                st.scrobbled = true;
            }
            (do_np, do_scrobble, st.started_unix)
        };

        let mut status_out = None;

        if send_np {
            let mut params = BTreeMap::new();
            params.insert("method".to_owned(), "track.updateNowPlaying".to_owned());
            params.insert("api_key".to_owned(), cfg.lastfm_api_key.trim().to_owned());
            params.insert("sk".to_owned(), cfg.lastfm_session_key.trim().to_owned());
            params.insert("artist".to_owned(), track.artist.trim().to_owned());
            params.insert("track".to_owned(), track.title.trim().to_owned());
            if !track.album.trim().is_empty() {
                params.insert("album".to_owned(), track.album.trim().to_owned());
            }
            if track.duration_ms >= 1000 {
                params.insert("duration".to_owned(), (track.duration_ms / 1000).to_string());
            }
            let _ = self
                .lastfm_signed_post(params, cfg.lastfm_api_secret.trim())
                .await;
        }

        if send_scrobble {
            let mut params = BTreeMap::new();
            params.insert("method".to_owned(), "track.scrobble".to_owned());
            params.insert("api_key".to_owned(), cfg.lastfm_api_key.trim().to_owned());
            params.insert("sk".to_owned(), cfg.lastfm_session_key.trim().to_owned());
            params.insert("artist[0]".to_owned(), track.artist.trim().to_owned());
            params.insert("track[0]".to_owned(), track.title.trim().to_owned());
            params.insert("timestamp[0]".to_owned(), started_ts.to_string());
            if !track.album.trim().is_empty() {
                params.insert("album[0]".to_owned(), track.album.trim().to_owned());
            }
            match self
                .lastfm_signed_post(params, cfg.lastfm_api_secret.trim())
                .await
            {
                Ok(_) => {
                    status_out = Some(format!("Scrobbled \"{}\"", track.title.trim()));
                }
                Err(e) => {
                    status_out = Some(format!("Scrobble error: {e}"));
                }
            }
        }

        status_out
    }

    pub async fn start_lastfm_auth(
        &self,
        api_key: &str,
        api_secret: &str,
    ) -> Result<(String, String), String> {
        let key = api_key.trim();
        let secret = api_secret.trim();
        if key.is_empty() || secret.is_empty() {
            return Err("Enter your Last.fm API Key and Secret first".to_owned());
        }
        let mut params = BTreeMap::new();
        params.insert("method".to_owned(), "auth.getToken".to_owned());
        params.insert("api_key".to_owned(), key.to_owned());
        let val = self.lastfm_signed_get(params, secret).await?;
        let token = val
            .get("token")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Last.fm did not return an auth token".to_owned())?
            .to_owned();
        let url = format!("https://www.last.fm/api/auth/?api_key={key}&token={token}");
        Ok((token, url))
    }

    pub async fn complete_lastfm_auth(
        &self,
        api_key: &str,
        api_secret: &str,
        token: &str,
    ) -> Result<(String, String), String> {
        let key = api_key.trim();
        let secret = api_secret.trim();
        let tok = token.trim();
        if key.is_empty() || secret.is_empty() || tok.is_empty() {
            return Err("Missing API key, secret, or pending token".to_owned());
        }
        let mut params = BTreeMap::new();
        params.insert("method".to_owned(), "auth.getSession".to_owned());
        params.insert("api_key".to_owned(), key.to_owned());
        params.insert("token".to_owned(), tok.to_owned());
        let val = self.lastfm_signed_get(params, secret).await?;
        let username = val
            .pointer("/session/name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let sk = val
            .pointer("/session/key")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "Authorization not yet approved in browser".to_owned())?
            .to_owned();
        Ok((username, sk))
    }

    async fn lastfm_signed_get(
        &self,
        mut params: BTreeMap<String, String>,
        secret: &str,
    ) -> Result<Value, String> {
        let sig = lastfm_api_sig(&params, secret);
        params.insert("api_sig".to_owned(), sig);
        params.insert("format".to_owned(), "json".to_owned());
        let resp = self
            .http
            .get(LASTFM_API_ROOT)
            .query(&params)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let val: Value = resp.json().await.map_err(|e| e.to_string())?;
        if let Some(msg) = val.get("message").and_then(Value::as_str) {
            return Err(msg.to_owned());
        }
        Ok(val)
    }

    async fn lastfm_signed_post(
        &self,
        mut params: BTreeMap<String, String>,
        secret: &str,
    ) -> Result<Value, String> {
        let sig = lastfm_api_sig(&params, secret);
        params.insert("api_sig".to_owned(), sig);
        params.insert("format".to_owned(), "json".to_owned());
        let resp = self
            .http
            .post(LASTFM_API_ROOT)
            .form(&params)
            .send()
            .await
            .map_err(|e| e.to_string())?;
        let val: Value = resp.json().await.map_err(|e| e.to_string())?;
        if let Some(msg) = val.get("message").and_then(Value::as_str) {
            return Err(msg.to_owned());
        }
        Ok(val)
    }
}

fn lastfm_api_sig(params: &BTreeMap<String, String>, secret: &str) -> String {
    let mut raw = String::new();
    for (k, v) in params {
        if k == "format" || k == "callback" {
            continue;
        }
        raw.push_str(k);
        raw.push_str(v);
    }
    raw.push_str(secret);
    md5_hex(raw.as_bytes())
}

// Pure-Rust RFC 1321 MD5 for Last.fm api_sig (zero external dependencies)
fn md5_hex(input: &[u8]) -> String {
    const S: [u32; 64] = [
        7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 7, 12, 17, 22, 5, 9, 14, 20, 5, 9, 14, 20, 5,
        9, 14, 20, 5, 9, 14, 20, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 4, 11, 16, 23, 6, 10,
        15, 21, 6, 10, 15, 21, 6, 10, 15, 21, 6, 10, 15, 21,
    ];
    const K: [u32; 64] = [
        0xd76aa478, 0xe8c7b756, 0x242070db, 0xc1bdceee, 0xf57c0faf, 0x4787c62a, 0xa8304613,
        0xfd469501, 0x698098d8, 0x8b44f7af, 0xffff5bb1, 0x895cd7be, 0x6b901122, 0xfd987193,
        0xa679438e, 0x49b40821, 0xf61e2562, 0xc040b340, 0x265e5a51, 0xe9b6c7aa, 0xd62f105d,
        0x02441453, 0xd8a1e681, 0xe7d3fbc8, 0x21e1cde6, 0xc33707d6, 0xf4d50d87, 0x455a14ed,
        0xa9e3e905, 0xfcefa3f8, 0x676f02d9, 0x8d2a4c8a, 0xfffa3942, 0x8771f681, 0x6d9d6122,
        0xfde5380c, 0xa4beea44, 0x4bdecfa9, 0xf6bb4b60, 0xbebfbc70, 0x289b7ec6, 0xeaa127fa,
        0xd4ef3085, 0x04881d05, 0xd9d4d039, 0xe6db99e5, 0x1fa27cf8, 0xc4ac5665, 0xf4292244,
        0x432aff97, 0xab9423a7, 0xfc93a039, 0x655b59c3, 0x8f0ccc92, 0xffeff47d, 0x85845dd1,
        0x6fa87e4f, 0xfe2ce6e0, 0xa3014314, 0x4e0811a1, 0xf7537e82, 0xbd3af235, 0x2ad7d2bb,
        0xeb86d391,
    ];

    let mut msg = input.to_vec();
    let bit_len = (input.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_le_bytes());

    let mut a0: u32 = 0x67452301;
    let mut b0: u32 = 0xefcdab89;
    let mut c0: u32 = 0x98badcfe;
    let mut d0: u32 = 0x10325476;

    for chunk in msg.chunks_exact(64) {
        let mut m = [0u32; 16];
        for (i, w) in m.iter_mut().enumerate() {
            let j = i * 4;
            *w = u32::from_le_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        let (mut a, mut b, mut c, mut d) = (a0, b0, c0, d0);
        for i in 0..64 {
            let (f, g) = match i {
                0..=15 => ((b & c) | ((!b) & d), i),
                16..=31 => ((d & b) | ((!d) & c), (5 * i + 1) % 16),
                32..=47 => (b ^ c ^ d, (3 * i + 5) % 16),
                _ => (c ^ (b | (!d)), (7 * i) % 16),
            };
            let tmp = d;
            d = c;
            c = b;
            let sum = a.wrapping_add(f).wrapping_add(K[i]).wrapping_add(m[g]);
            b = b.wrapping_add(sum.rotate_left(S[i]));
            a = tmp;
        }
        a0 = a0.wrapping_add(a);
        b0 = b0.wrapping_add(b);
        c0 = c0.wrapping_add(c);
        d0 = d0.wrapping_add(d);
    }

    let mut out = String::with_capacity(32);
    for w in [a0, b0, c0, d0] {
        for byte in w.to_le_bytes() {
            out.push_str(&format!("{byte:02x}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::IntegrationConfig;

    #[test]
    fn discord_state_defaults_to_artist_without_repeating_album() {
        let track = super::TrackSnapshot {
            artist: "LCD Soundsystem".into(),
            album: "x-ray eyes - Single".into(),
            ..Default::default()
        };
        for cfg in [
            IntegrationConfig::default(),
            serde_json::from_str("{}").unwrap(),
        ] {
            let state = super::format_template(&cfg.discord_state_format, &track);
            let album = super::format_template(&cfg.discord_large_text_format, &track);
            assert_eq!(state, "LCD Soundsystem");
            assert_eq!(album, "x-ray eyes - Single");
        }
    }

    #[test]
    fn discord_artwork_skips_urls_discord_rejects() {
        let short = format!("https://example.com/{}", "a".repeat(200));
        let long = format!("https://example.com/{}", "a".repeat(300));
        assert_eq!(super::discord_artwork_url(&short), Some(short.as_str()));
        assert_eq!(super::discord_artwork_url(&long), None);
        assert_eq!(super::discord_artwork_url("ftp://x"), None);
        assert_eq!(super::discord_artwork_url(""), None);
    }

    #[test]
    fn musicbrainz_cover_lookup_matches_only_confident_releases() {
        let query = super::musicbrainz_query("Pink \"Floyd\"", "The Wall");
        assert_eq!(query, r#"release:"The Wall" AND artist:"Pink \"Floyd\"""#);

        let search = serde_json::json!({
            "releases": [{ "id": "mbid-1", "score": 100 }, { "id": "mbid-2", "score": 100 }]
        });
        assert_eq!(super::musicbrainz_release_id(&search).as_deref(), Some("mbid-1"));

        let weak = serde_json::json!({ "releases": [{ "id": "mbid-1", "score": 60 }] });
        assert_eq!(super::musicbrainz_release_id(&weak), None);
        assert_eq!(super::musicbrainz_release_id(&serde_json::json!({})), None);

        let cover = serde_json::json!({
            "images": [
                { "front": false, "id": 1 },
                { "front": true, "id": 2 }
            ]
        });
        assert_eq!(
            super::cover_art_url("mbid-1", &cover).as_deref(),
            Some("https://coverartarchive.org/release/mbid-1/2-500.jpg")
        );
        assert_eq!(super::cover_art_url("mbid-1", &serde_json::json!({ "images": [] })), None);
    }

    #[test]
    fn discord_button_only_links_catalog_tracks() {
        let catalog = super::TrackSnapshot {
            track_id: "1506824657".into(),
            storefront: "pl".into(),
            ..Default::default()
        };
        assert_eq!(
            super::discord_button_url(&catalog).as_deref(),
            Some("https://music.apple.com/pl/song/1506824657")
        );

        let upload = super::TrackSnapshot {
            track_id: "i.AbC123".into(),
            ..Default::default()
        };
        assert_eq!(super::discord_button_url(&upload), None);

        let unknown = super::TrackSnapshot::default();
        assert_eq!(super::discord_button_url(&unknown), None);
    }

    #[test]
    fn discord_reply_error_is_reported_only_for_error_events() {
        let rejected = br#"{"cmd":"SET_ACTIVITY","evt":"ERROR","data":{"code":4000,"message":"bad"}}"#;
        assert_eq!(
            super::discord_reply_error(rejected).as_deref(),
            Some(r#"{"code":4000,"message":"bad"}"#)
        );

        let accepted = br#"{"cmd":"SET_ACTIVITY","evt":null,"data":{}}"#;
        assert_eq!(super::discord_reply_error(accepted), None);
        assert_eq!(super::discord_reply_error(b"not json"), None);
    }

    #[test]
    fn wrapper_url_is_optional_and_reads_legacy_temari_setting() {
        let configured: IntegrationConfig =
            serde_json::from_str(r#"{"wrapperUrl":"http://127.0.0.1:12340"}"#)
                .expect("deserialize wrapper URL");
        assert_eq!(configured.wrapper_url, "http://127.0.0.1:12340");

        let legacy: IntegrationConfig =
            serde_json::from_str(r#"{"temariServerUrl":"http://127.0.0.1:12340"}"#)
                .expect("deserialize legacy Temari URL");
        assert_eq!(legacy.wrapper_url, "http://127.0.0.1:12340");

        let legacy: IntegrationConfig =
            serde_json::from_str("{}").expect("deserialize legacy integration config");
        assert!(legacy.wrapper_url.is_empty());
    }
}
