use crate::client::{AmpClient, ApiError};
use crate::query::AmpQuery;
use amuseic_core::artwork::{ArtworkFormat, format_artwork_url_js};
use amuseic_core::models::PinItem;
use amuseic_core::resource_map::{ResourceMapper, extract_data_identifiers};
use reqwest::Method;
use serde_json::Value;
use std::time::Duration;
use thiserror::Error;

pub const DEFAULT_PINS_LIMIT: usize = 6;
// Bounded to 250ms x 12 (~2.75s) to avoid hanging UI tasks on eventual-consistency lag.
pub const DEFAULT_POLL_INTERVAL_MS: u64 = 250;
pub const DEFAULT_POLL_MAX_ATTEMPTS: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PinResultStatus {
    Success,
    MaxPins,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinMutationResult {
    pub pins: Vec<PinItem>,
    pub status: PinResultStatus,
}

#[derive(Debug, Error)]
pub enum PinError {
    #[error("AMP API error: {0}")]
    Api(#[from] ApiError),
    #[error("Request to Music API failed: {operation} (status {status})")]
    RequestFailed { operation: String, status: u16 },
    #[error("Failed getting library pins after polling")]
    PollingTimedOut,
}

#[derive(Debug, Clone, Copy)]
pub struct PollConfig {
    pub interval: Duration,
    pub max_attempts: usize,
}

impl Default for PollConfig {
    fn default() -> Self {
        Self {
            interval: Duration::from_millis(DEFAULT_POLL_INTERVAL_MS),
            max_attempts: DEFAULT_POLL_MAX_ATTEMPTS,
        }
    }
}

fn pins_get_query(lang: &str) -> AmpQuery {
    AmpQuery::new(lang)
        .param("meta", "libraryPin")
        .param("limit", DEFAULT_PINS_LIMIT.to_string())
        .param("include[library-songs]", "albums,playlists,artists")
        .param("include[library-music-videos]", "albums,playlists,artists")
        .param("include[library-artists]", "catalog")
        .param("fields[artists]", "artwork")
}

pub async fn get_library_pins(client: &AmpClient, lang: &str) -> Result<Vec<PinItem>, PinError> {
    let q = pins_get_query(lang);
    let (status, body_text, url) = client
        .request_raw(Method::GET, "/v1/me/library/pins", &q, None)
        .await?;

    if status.as_u16() > 299 {
        return Err(PinError::RequestFailed {
            operation: "Get Library Pin".into(),
            status: status.as_u16(),
        });
    }
    if body_text.trim().is_empty() {
        return Err(ApiError::EmptyBody(url).into());
    }
    let body: Value = serde_json::from_str(&body_text)
        .map_err(|e| ApiError::DeveloperToken(format!("JSON parse error: {e}")))?;
    Ok(hydrate_pins(&body))
}

pub async fn add_library_pin(
    client: &AmpClient,
    lang: &str,
    item_id: &str,
    poll: PollConfig,
) -> Result<PinMutationResult, PinError> {
    let q = AmpQuery::new(lang);
    let path = format!("/v1/me/library/pins/{item_id}");
    let (status, _body, _url) = client
        .request_raw(Method::POST, &path, &q, Some(String::new()))
        .await?;

    if status.as_u16() == 400 {
        let current = get_library_pins(client, lang).await?;
        return Ok(PinMutationResult {
            pins: current,
            status: PinResultStatus::MaxPins,
        });
    }
    if status.as_u16() > 299 {
        return Err(PinError::RequestFailed {
            operation: "Add Library Pin".into(),
            status: status.as_u16(),
        });
    }

    let pins = poll_until_consistent(client, lang, poll, |list| {
        list.iter().any(|p| p.id == item_id)
    })
    .await?;

    Ok(PinMutationResult {
        pins,
        status: PinResultStatus::Success,
    })
}

pub async fn delete_library_pin(
    client: &AmpClient,
    lang: &str,
    item_id: &str,
    poll: PollConfig,
) -> Result<PinMutationResult, PinError> {
    let q = AmpQuery::new(lang);
    let path = format!("/v1/me/library/pins/{item_id}");
    let (status, _body, _url) = client.request_raw(Method::DELETE, &path, &q, None).await?;

    if status.as_u16() > 299 {
        return Err(PinError::RequestFailed {
            operation: "Delete Library Pin".into(),
            status: status.as_u16(),
        });
    }

    let pins = poll_until_consistent(client, lang, poll, |list| {
        !list.iter().any(|p| p.id == item_id)
    })
    .await?;

    Ok(PinMutationResult {
        pins,
        status: PinResultStatus::Success,
    })
}

pub async fn move_library_pin(
    client: &AmpClient,
    lang: &str,
    item_id: &str,
    after: Option<&str>,
    poll: PollConfig,
) -> Result<PinMutationResult, PinError> {
    let anchor = after.unwrap_or("top");
    let q = AmpQuery::new(lang).param("after", anchor);
    let path = format!("/v1/me/library/pins/{item_id}");
    let (status, _body, _url) = client.request_raw(Method::POST, &path, &q, None).await?;

    if status.as_u16() > 299 {
        return Err(PinError::RequestFailed {
            operation: "Move Library Pin".into(),
            status: status.as_u16(),
        });
    }

    let pins = poll_until_consistent(client, lang, poll, |_| true).await?;
    Ok(PinMutationResult {
        pins,
        status: PinResultStatus::Success,
    })
}

pub async fn update_library_pin_action(
    client: &AmpClient,
    lang: &str,
    item_id: &str,
    action: &str,
    poll: PollConfig,
) -> Result<PinMutationResult, PinError> {
    let q = AmpQuery::new(lang).param("action", action);
    let path = format!("/v1/me/library/pins/{item_id}");
    let (status, _body, _url) = client.request_raw(Method::PATCH, &path, &q, None).await?;

    if status.as_u16() > 299 {
        return Err(PinError::RequestFailed {
            operation: "Update Library Pin".into(),
            status: status.as_u16(),
        });
    }

    let pins = poll_until_consistent(client, lang, poll, |list| {
        list.iter()
            .any(|p| p.id == item_id && p.default_action == action)
    })
    .await?;

    Ok(PinMutationResult {
        pins,
        status: PinResultStatus::Success,
    })
}

pub async fn poll_until_consistent<F>(
    client: &AmpClient,
    lang: &str,
    config: PollConfig,
    predicate: F,
) -> Result<Vec<PinItem>, PinError>
where
    F: Fn(&[PinItem]) -> bool,
{
    let attempts = config.max_attempts.max(1);
    for attempt in 0..attempts {
        let pins = get_library_pins(client, lang).await?;
        if predicate(&pins) {
            return Ok(pins);
        }
        if attempt + 1 < attempts {
            tokio::time::sleep(config.interval).await;
        }
    }
    Err(PinError::PollingTimedOut)
}

fn route_for_resource(resource_type: &str, id: &str) -> String {
    match resource_type {
        "library-albums" => format!("/library/albums/{id}"),
        "library-playlists" => format!("/library/playlist/{id}"),
        "library-artists" => format!("/library/artist/{id}"),
        "albums" => format!("/album/{id}"),
        "playlists" => format!("/playlist/{id}"),
        "artists" => format!("/artist/{id}"),
        "songs" => format!("/song/{id}"),
        "music-videos" => format!("/music-video/{id}"),
        _ => format!("/{resource_type}/{id}"),
    }
}

fn resolve_parent_route(mapper: &ResourceMapper, res: &Value) -> Option<String> {
    for rel in ["albums", "playlists", "artists", "catalog"] {
        if let Some(parent) = mapper.related(res, rel).into_iter().next() {
            let ptype = parent.get("type").and_then(Value::as_str).unwrap_or("");
            let pid = parent.get("id").and_then(Value::as_str).unwrap_or("");
            if !ptype.is_empty() && !pid.is_empty() {
                return Some(route_for_resource(ptype, pid));
            }
        }
    }
    None
}

pub fn hydrate_pins(body: &Value) -> Vec<PinItem> {
    let mapper = ResourceMapper::from_response(body);
    let idents = extract_data_identifiers(body);
    let mut pins = Vec::with_capacity(idents.len());

    for ident in idents {
        let Some(res) = mapper.resource(&ident.id, &ident.resource_type) else {
            continue;
        };
        let cat = mapper.related(res, "catalog").into_iter().next();

        let title = res
            .pointer("/attributes/name")
            .and_then(Value::as_str)
            .or_else(|| cat.and_then(|c| c.pointer("/attributes/name").and_then(Value::as_str)))
            .unwrap_or("")
            .to_owned();

        let subtitle = res
            .pointer("/attributes/artistName")
            .or_else(|| res.pointer("/attributes/curatorName"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();

        let art_raw = cat
            .and_then(|c| c.pointer("/attributes/artwork/url").and_then(Value::as_str))
            .or_else(|| {
                res.pointer("/attributes/artwork/url")
                    .and_then(Value::as_str)
            })
            .unwrap_or("");
        let artwork_url =
            format_artwork_url_js(art_raw, 60, 60, Some("bb"), None, ArtworkFormat::Webp, 2.0);

        let pin_meta = res.get("meta").and_then(|m| m.get("libraryPin"));
        let default_action = pin_meta
            .and_then(|m| m.get("action").or_else(|| m.get("defaultAction")))
            .and_then(Value::as_str)
            .unwrap_or("play")
            .to_owned();
        let position_id = pin_meta
            .and_then(|m| m.get("positionUUID").or_else(|| m.get("positionID")))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let can_edit = res
            .pointer("/attributes/canEdit")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let is_explicit = res
            .pointer("/attributes/contentRating")
            .and_then(Value::as_str)
            == Some("explicit");

        let route_path = match ident.resource_type.as_str() {
            "library-songs" => {
                resolve_parent_route(&mapper, res).unwrap_or_else(|| "/library/songs".to_owned())
            }
            "library-music-videos" => resolve_parent_route(&mapper, res)
                .unwrap_or_else(|| "/library/music-videos".to_owned()),
            other => route_for_resource(other, &ident.id),
        };

        pins.push(PinItem {
            id: ident.id,
            kind: ident.resource_type,
            title,
            subtitle,
            artwork_url,
            route_path,
            default_action,
            can_edit,
            is_explicit,
            position_id,
        });
    }

    pins
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    async fn spawn_mock_server<F>(handler: F) -> String
    where
        F: Fn(&str, &str, usize) -> (u16, String) + Send + Sync + 'static,
    {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let counter = Arc::new(AtomicUsize::new(0));
        let handler = Arc::new(handler);

        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    break;
                };
                let counter = Arc::clone(&counter);
                let handler = Arc::clone(&handler);
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = stream.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first_line = req.lines().next().unwrap_or("");
                    let mut parts = first_line.split_whitespace();
                    let method = parts.next().unwrap_or("GET");
                    let path = parts.next().unwrap_or("/");
                    let call_idx = counter.fetch_add(1, Ordering::SeqCst);
                    let (status, body) = handler(method, path, call_idx);
                    let resp = format!(
                        "HTTP/1.1 {status} OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes()).await;
                });
            }
        });

        format!("http://{addr}")
    }

    #[tokio::test]
    async fn add_pin_polls_until_eventual_consistency_reflects_item() {
        let get_calls = Arc::new(AtomicUsize::new(0));
        let get_calls_clone = Arc::clone(&get_calls);

        let base = spawn_mock_server(move |method, path, _| {
            if method == "POST" && path.starts_with("/v1/me/library/pins/l.123") {
                return (200, "{}".into());
            }
            if method == "GET" && path.starts_with("/v1/me/library/pins") {
                let n = get_calls_clone.fetch_add(1, Ordering::SeqCst);
                if n < 2 {
                    return (
                        200,
                        json!({ "data": [], "resources": {} }).to_string(),
                    );
                }
                return (
                    200,
                    json!({
                        "data": [{ "id": "l.123", "type": "library-albums" }],
                        "resources": {
                            "library-albums": {
                                "l.123": {
                                    "id": "l.123",
                                    "type": "library-albums",
                                    "attributes": { "name": "Discovery", "artistName": "Daft Punk" },
                                    "meta": { "libraryPin": { "action": "play", "positionUUID": "pos-1" } }
                                }
                            }
                        }
                    })
                    .to_string(),
                );
            }
            (404, "{}".into())
        })
        .await;

        let client = AmpClient::with_base_url(base).unwrap();
        client
            .set_developer_token(Some("eyJtest.eyJtest.sig".into()))
            .await;
        client.set_user_token(Some("user-tok".into())).await;

        let poll = PollConfig {
            interval: Duration::from_millis(5),
            max_attempts: 5,
        };
        let res = add_library_pin(&client, "en-GB", "l.123", poll)
            .await
            .unwrap();
        assert_eq!(res.status, PinResultStatus::Success);
        assert_eq!(res.pins.len(), 1);
        assert_eq!(res.pins[0].id, "l.123");
        assert_eq!(res.pins[0].title, "Discovery");
        assert_eq!(get_calls.load(Ordering::SeqCst), 3);
    }

    #[tokio::test]
    async fn add_pin_maps_http_400_to_max_pins_and_refetches() {
        let base = spawn_mock_server(move |method, path, _| {
            if method == "POST" && path.starts_with("/v1/me/library/pins/l.over") {
                return (400, json!({ "errors": [{ "status": "400" }] }).to_string());
            }
            if method == "GET" && path.starts_with("/v1/me/library/pins") {
                return (
                    200,
                    json!({
                        "data": [{ "id": "l.existing", "type": "library-playlists" }],
                        "resources": {
                            "library-playlists": {
                                "l.existing": {
                                    "id": "l.existing",
                                    "type": "library-playlists",
                                    "attributes": { "name": "Chill Mix" }
                                }
                            }
                        }
                    })
                    .to_string(),
                );
            }
            (404, "{}".into())
        })
        .await;

        let client = AmpClient::with_base_url(base).unwrap();
        client
            .set_developer_token(Some("eyJtest.eyJtest.sig".into()))
            .await;
        client.set_user_token(Some("user-tok".into())).await;

        let res = add_library_pin(&client, "en-GB", "l.over", PollConfig::default())
            .await
            .unwrap();
        assert_eq!(res.status, PinResultStatus::MaxPins);
        assert_eq!(res.pins.len(), 1);
        assert_eq!(res.pins[0].id, "l.existing");
    }

    #[tokio::test]
    async fn delete_and_update_pin_poll_until_consistent() {
        let del_polls = Arc::new(AtomicUsize::new(0));
        let del_polls_clone = Arc::clone(&del_polls);

        let base = spawn_mock_server(move |method, path, _| {
            if method == "PATCH" && path.starts_with("/v1/me/library/pins/l.1") {
                return (200, "{}".into());
            }
            if method == "DELETE" && path.starts_with("/v1/me/library/pins/l.1") {
                return (204, String::new());
            }
            if method == "GET" && path.starts_with("/v1/me/library/pins") {
                let n = del_polls_clone.fetch_add(1, Ordering::SeqCst);
                if n == 0 {
                    return (
                        200,
                        json!({
                            "data": [{ "id": "l.1", "type": "library-albums" }],
                            "resources": {
                                "library-albums": {
                                    "l.1": {
                                        "id": "l.1",
                                        "type": "library-albums",
                                        "attributes": { "name": "A" },
                                        "meta": { "libraryPin": { "action": "shuffle", "positionUUID": "pos-1" } }
                                    }
                                }
                            }
                        })
                        .to_string(),
                    );
                }
                return (200, json!({ "data": [], "resources": {} }).to_string());
            }
            (404, "{}".into())
        })
        .await;

        let client = AmpClient::with_base_url(base).unwrap();
        client
            .set_developer_token(Some("eyJtest.eyJtest.sig".into()))
            .await;
        client.set_user_token(Some("user-tok".into())).await;

        let poll = PollConfig {
            interval: Duration::from_millis(5),
            max_attempts: 4,
        };
        let updated = update_library_pin_action(&client, "en-GB", "l.1", "shuffle", poll)
            .await
            .unwrap();
        assert_eq!(updated.pins[0].default_action, "shuffle");

        let deleted = delete_library_pin(&client, "en-GB", "l.1", poll)
            .await
            .unwrap();
        assert!(deleted.pins.is_empty());
    }

    #[tokio::test]
    async fn f018_pin_mutations_keep_format_map_and_preserve_empty_after() {
        let seen = Arc::new(std::sync::Mutex::new(Vec::<(String, String)>::new()));
        let seen_clone = Arc::clone(&seen);
        let phase = Arc::new(AtomicUsize::new(0));
        let phase_clone = Arc::clone(&phase);

        let base = spawn_mock_server(move |method, path, _| {
            seen_clone
                .lock()
                .unwrap()
                .push((method.to_owned(), path.to_owned()));

            if method == "GET" && path.starts_with("/v1/me/library/pins") {
                let p = phase_clone.load(Ordering::SeqCst);
                if p == 0 {
                    return (
                        200,
                        json!({
                            "data": [{ "id": "l.1", "type": "library-albums" }],
                            "resources": {
                                "library-albums": {
                                    "l.1": {
                                        "id": "l.1",
                                        "type": "library-albums",
                                        "attributes": { "name": "A" },
                                        "meta": { "libraryPin": { "action": "play", "positionUUID": "pos-1" } }
                                    }
                                }
                            }
                        })
                        .to_string(),
                    );
                } else if p == 1 {
                    return (
                        200,
                        json!({
                            "data": [{ "id": "l.1", "type": "library-albums" }],
                            "resources": {
                                "library-albums": {
                                    "l.1": {
                                        "id": "l.1",
                                        "type": "library-albums",
                                        "attributes": { "name": "A" },
                                        "meta": { "libraryPin": { "action": "shuffle", "positionUUID": "pos-1" } }
                                    }
                                }
                            }
                        })
                        .to_string(),
                    );
                }
                return (200, json!({ "data": [], "resources": {} }).to_string());
            }
            (200, "{}".into())
        })
        .await;

        let client = AmpClient::with_base_url(base).unwrap();
        client
            .set_developer_token(Some("eyJtest.eyJtest.sig".into()))
            .await;
        client.set_user_token(Some("user-tok".into())).await;

        let poll = PollConfig {
            interval: Duration::from_millis(1),
            max_attempts: 2,
        };

        add_library_pin(&client, "en-GB", "l.1", poll)
            .await
            .unwrap();
        phase.store(1, Ordering::SeqCst);
        update_library_pin_action(&client, "en-GB", "l.1", "shuffle", poll)
            .await
            .unwrap();
        move_library_pin(&client, "en-GB", "l.1", Some(""), poll)
            .await
            .unwrap();
        move_library_pin(&client, "en-GB", "l.1", None, poll)
            .await
            .unwrap();
        phase.store(2, Ordering::SeqCst);
        delete_library_pin(&client, "en-GB", "l.1", poll)
            .await
            .unwrap();

        let requests = seen.lock().unwrap();
        let mutations: Vec<&(String, String)> =
            requests.iter().filter(|(m, _)| m != "GET").collect();
        assert_eq!(mutations.len(), 5);

        for (method, path) in &mutations {
            assert!(
                path.contains("format%5Bresources%5D=map"),
                "{method} {path} missing format[resources]=map"
            );
        }

        let move_empty = &mutations[2].1;
        assert!(
            move_empty.contains("after=&") || move_empty.ends_with("after="),
            "expected empty after= in {move_empty}"
        );
        assert!(
            !move_empty.contains("after=top"),
            "empty after=\"\" must not be treated as top: {move_empty}"
        );

        let move_none = &mutations[3].1;
        assert!(
            move_none.contains("after=top"),
            "expected after=top for None in {move_none}"
        );
    }

    #[test]
    fn f010_library_music_videos_routing_and_parent_container_fallbacks() {
        let body = json!({
            "data": [
                { "id": "i.song_playlist", "type": "library-songs" },
                { "id": "i.song_artist", "type": "library-songs" },
                { "id": "i.song_catalog", "type": "library-songs" },
                { "id": "i.mv_album", "type": "library-music-videos" },
                { "id": "i.mv_orphan", "type": "library-music-videos" }
            ],
            "resources": {
                "library-songs": {
                    "i.song_playlist": {
                        "id": "i.song_playlist",
                        "type": "library-songs",
                        "attributes": { "name": "Song In Playlist" },
                        "relationships": {
                            "playlists": { "data": [{ "id": "p.42", "type": "library-playlists" }] }
                        }
                    },
                    "i.song_artist": {
                        "id": "i.song_artist",
                        "type": "library-songs",
                        "attributes": { "name": "Song By Artist" },
                        "relationships": {
                            "artists": { "data": [{ "id": "r.77", "type": "library-artists" }] }
                        }
                    },
                    "i.song_catalog": {
                        "id": "i.song_catalog",
                        "type": "library-songs",
                        "attributes": { "name": "Song With Catalog" },
                        "relationships": {
                            "catalog": { "data": [{ "id": "12345", "type": "songs" }] }
                        }
                    }
                },
                "library-music-videos": {
                    "i.mv_album": {
                        "id": "i.mv_album",
                        "type": "library-music-videos",
                        "attributes": { "name": "MV On Album" },
                        "relationships": {
                            "albums": { "data": [{ "id": "l.99", "type": "library-albums" }] }
                        }
                    },
                    "i.mv_orphan": {
                        "id": "i.mv_orphan",
                        "type": "library-music-videos",
                        "attributes": { "name": "Orphan MV" }
                    }
                },
                "library-playlists": {
                    "p.42": { "id": "p.42", "type": "library-playlists", "attributes": { "name": "PL" } }
                },
                "library-artists": {
                    "r.77": { "id": "r.77", "type": "library-artists", "attributes": { "name": "Artist" } }
                },
                "library-albums": {
                    "l.99": { "id": "l.99", "type": "library-albums", "attributes": { "name": "Album" } }
                },
                "songs": {
                    "12345": { "id": "12345", "type": "songs", "attributes": { "name": "Catalog Song" } }
                }
            }
        });

        let pins = hydrate_pins(&body);
        assert_eq!(pins.len(), 5);
        assert_eq!(pins[0].route_path, "/library/playlist/p.42");
        assert_eq!(pins[1].route_path, "/library/artist/r.77");
        assert_eq!(pins[2].route_path, "/song/12345");
        assert_eq!(pins[3].route_path, "/library/albums/l.99");
        assert_eq!(pins[4].route_path, "/library/music-videos");
    }

    #[test]
    fn f009_default_poll_config_is_bounded_250ms_x_12() {
        let cfg = PollConfig::default();
        assert_eq!(cfg.interval, Duration::from_millis(250));
        assert_eq!(cfg.max_attempts, 12);
    }
}
