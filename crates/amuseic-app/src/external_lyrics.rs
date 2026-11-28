use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use amuseic_lyrics::external::{
    parse_kpoe_json, parse_lrclib_json, parse_unison_json, score_lyrics,
};
use amuseic_lyrics::{ParseOptions, ParsedLyrics, parse_lyrics_with_options};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::task::JoinSet;
use tokio::time::Instant;

const KPOE_SERVERS: &[&str] = &[
    "https://lyricsplus.prjktla.my.id",
    "https://lyricsplus.binimum.org",
    "https://lyricsplus.prjktla.workers.dev",
];
const KPOE_SOURCE_ORDER: &str = "lyricsplus,qq";
const EXTERNAL_DISK_CACHE_TTL_SECS: u64 = 5 * 60 * 60;
const SMART_PICKER_GRACE_MS: u64 = 2000;

const LRCRED_BASE_URL: &str = "https://lrc.red/api/v1";
const UNISON_BASE_URL: &str = "https://unison.boidu.dev";
const LRCLIB_BASE_URL: &str = "https://lrclib.net/api/get";

static EXT_HTTP_CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .timeout(Duration::from_secs(8))
        .user_agent("Amuseic/0.1 (YouLyPlus-ExternalLyrics)")
        .build()
        .unwrap_or_else(|_| Client::new())
});

static LAST_KPOE_SERVER: LazyLock<Mutex<Option<String>>> = LazyLock::new(|| Mutex::new(None));

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedLyricsEntry {
    pub song_id: String,
    pub provider: String,
    pub parsed: ParsedLyrics,
}

#[derive(Debug, Serialize, Deserialize)]
struct DiskExternalCacheEntry {
    cached_at_epoch_secs: u64,
    song_id: String,
    provider: String,
    parsed: ParsedLyrics,
}

static SESSION_LYRICS_CACHE: LazyLock<Mutex<HashMap<String, CachedLyricsEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn now_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn external_lyrics_cache_dir() -> PathBuf {
    #[cfg(target_os = "macos")]
    let base = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Library")
        .join("Caches")
        .join("amuseic");
    #[cfg(target_os = "windows")]
    let base = std::env::var_os("LOCALAPPDATA")
        .filter(|v| !v.is_empty())
        .map(|v| PathBuf::from(v).join("amuseic"))
        .unwrap_or_else(|| {
            std::env::var_os("USERPROFILE")
                .or_else(|| std::env::var_os("HOME"))
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join(".cache")
                .join("amuseic")
        });
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let base = std::env::var_os("XDG_CACHE_HOME")
        .filter(|v| !v.is_empty())
        .map(|v| PathBuf::from(v).join("amuseic"))
        .unwrap_or_else(|| {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(std::env::temp_dir)
                .join(".cache")
                .join("amuseic")
        });
    base.join("external_lyrics")
}

fn fnv1a_hex(input: &str) -> String {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in input.as_bytes() {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("{hash:016x}")
}

pub fn get_cached_session_lyrics(key: &str) -> Option<CachedLyricsEntry> {
    SESSION_LYRICS_CACHE
        .lock()
        .ok()
        .and_then(|map| map.get(key).cloned())
}

pub fn put_cached_session_lyrics(key: String, entry: CachedLyricsEntry) {
    if let Ok(mut map) = SESSION_LYRICS_CACHE.lock() {
        if map.len() >= 128 {
            if let Some(first_key) = map.keys().next().cloned() {
                map.remove(&first_key);
            }
        }
        map.insert(key, entry);
    }
}

pub fn get_cached_external_disk(key: &str) -> Option<CachedLyricsEntry> {
    let path = external_lyrics_cache_dir().join(format!("{}.json", fnv1a_hex(key)));
    get_cached_external_disk_at(&path, now_epoch_secs())
}

fn get_cached_external_disk_at(path: &std::path::Path, now_secs: u64) -> Option<CachedLyricsEntry> {
    let raw = std::fs::read_to_string(path).ok()?;
    let entry: DiskExternalCacheEntry = serde_json::from_str(&raw).ok()?;
    if now_secs.saturating_sub(entry.cached_at_epoch_secs) >= EXTERNAL_DISK_CACHE_TTL_SECS {
        let _ = std::fs::remove_file(path);
        return None;
    }
    Some(CachedLyricsEntry {
        song_id: entry.song_id,
        provider: entry.provider,
        parsed: entry.parsed,
    })
}

pub fn put_cached_external_disk(key: &str, entry: &CachedLyricsEntry) {
    let dir = external_lyrics_cache_dir();
    let path = dir.join(format!("{}.json", fnv1a_hex(key)));
    put_cached_external_disk_at(&path, entry, now_epoch_secs());
}

fn put_cached_external_disk_at(path: &std::path::Path, entry: &CachedLyricsEntry, now_secs: u64) {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let disk_entry = DiskExternalCacheEntry {
        cached_at_epoch_secs: now_secs,
        song_id: entry.song_id.clone(),
        provider: entry.provider.clone(),
        parsed: entry.parsed.clone(),
    };
    if let Ok(json) = serde_json::to_string(&disk_entry) {
        let _ = std::fs::write(path, json);
    }
}

#[derive(Debug, Clone)]
pub struct TrackLyricsQuery {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: f64,
    pub is_video: bool,
    pub isrc: Option<String>,
}

fn clean_video_title(title: &str) -> String {
    title
        .replace("(Official Video)", "")
        .replace("(Official Music Video)", "")
        .trim()
        .to_owned()
}

fn build_kpoe_findlyrics_url(query: &TrackLyricsQuery) -> String {
    let mut params: Vec<(&str, String)> = Vec::new();
    if !query.title.is_empty() {
        params.push(("title", query.title.clone()));
    }
    if !query.artist.is_empty() {
        params.push(("artist", query.artist.clone()));
    }
    if !query.album.is_empty() {
        params.push(("album", query.album.clone()));
    }
    if query.duration_secs > 0.0 {
        params.push(("duration", (query.duration_secs.round() as u64).to_string()));
    }
    let qs = serde_urlencoded_pairs(&params);
    if qs.is_empty() {
        "https://youlyplus.prjktla.my.id/findlyrics.html".to_owned()
    } else {
        format!("https://youlyplus.prjktla.my.id/findlyrics.html?{qs}")
    }
}

fn serde_urlencoded_pairs(pairs: &[(&str, String)]) -> String {
    let mut out = String::new();
    for (idx, (k, v)) in pairs.iter().enumerate() {
        if idx > 0 {
            out.push('&');
        }
        out.push_str(k);
        out.push('=');
        for b in v.as_bytes() {
            match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    out.push(*b as char);
                }
                b' ' => out.push('+'),
                _ => {
                    const HEX: &[u8; 16] = b"0123456789ABCDEF";
                    out.push('%');
                    out.push(HEX[(b >> 4) as usize] as char);
                    out.push(HEX[(b & 0x0f) as usize] as char);
                }
            }
        }
    }
    out
}

fn prioritized_kpoe_servers() -> Vec<String> {
    let last = LAST_KPOE_SERVER.lock().ok().and_then(|g| g.clone());
    let mut out = Vec::with_capacity(KPOE_SERVERS.len());
    if let Some(ref l) = last {
        if KPOE_SERVERS.contains(&l.as_str()) {
            out.push(l.clone());
        }
    }
    for &srv in KPOE_SERVERS {
        if last.as_deref() != Some(srv) {
            out.push(srv.to_owned());
        }
    }
    out
}

async fn fetch_kpoe_from_base(
    base_url: &str,
    query: &TrackLyricsQuery,
    opts: &ParseOptions,
) -> Option<ParsedLyrics> {
    let endpoint = format!("{}/v2/lyrics/get", base_url.trim_end_matches('/'));
    let mut attempts = Vec::new();
    attempts.push(query.clone());
    if query.isrc.is_some() {
        let mut no_isrc = query.clone();
        no_isrc.isrc = None;
        attempts.push(no_isrc);
    }

    for attempt in attempts {
        let mut params: Vec<(&str, String)> = vec![
            ("title", attempt.title.clone()),
            ("artist", attempt.artist.clone()),
            ("source", KPOE_SOURCE_ORDER.to_owned()),
        ];
        if attempt.duration_secs > 0.0 {
            params.push((
                "duration",
                (attempt.duration_secs.round() as u64).to_string(),
            ));
        }
        if !attempt.album.is_empty() {
            params.push(("album", attempt.album.clone()));
        }
        if let Some(ref isrc) = attempt.isrc {
            if !isrc.trim().is_empty() {
                params.push(("isrc", isrc.trim().to_owned()));
            }
        }

        let Ok(resp) = EXT_HTTP_CLIENT.get(&endpoint).query(&params).send().await else {
            continue;
        };
        if resp.status().is_success() {
            let Ok(body) = resp.text().await else {
                continue;
            };
            if let Some(mut parsed) = parse_kpoe_json(&body, opts) {
                if parsed.source_name.is_none() {
                    parsed.source_name = Some("Lyrics+".to_owned());
                }
                if parsed.source_url.is_none() {
                    parsed.source_url = Some(build_kpoe_findlyrics_url(&attempt));
                }
                return Some(parsed);
            }
        } else if resp.status().as_u16() != 404 {
            return None;
        }
    }
    None
}

async fn fetch_kpoe(
    query: &TrackLyricsQuery,
    custom_url: Option<&str>,
    opts: &ParseOptions,
) -> Option<ParsedLyrics> {
    if let Some(custom) = custom_url.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(p) = fetch_kpoe_from_base(custom, query, opts).await {
            return Some(p);
        }
        if query.is_video {
            let clean = clean_video_title(&query.title);
            let mut q2 = query.clone();
            q2.title = clean;
            q2.duration_secs = 0.0;
            if let Some(p) = fetch_kpoe_from_base(custom, &q2, opts).await {
                return Some(p);
            }
        }
        return None;
    }

    for srv in prioritized_kpoe_servers() {
        if let Some(p) = fetch_kpoe_from_base(&srv, query, opts).await {
            if let Ok(mut guard) = LAST_KPOE_SERVER.lock() {
                *guard = Some(srv);
            }
            return Some(p);
        }
        if query.is_video {
            let clean = clean_video_title(&query.title);
            if clean != query.title || query.duration_secs > 0.0 {
                let mut q2 = query.clone();
                q2.title = clean;
                q2.duration_secs = 0.0;
                if let Some(p) = fetch_kpoe_from_base(&srv, &q2, opts).await {
                    if let Ok(mut guard) = LAST_KPOE_SERVER.lock() {
                        *guard = Some(srv);
                    }
                    return Some(p);
                }
            }
        }
    }
    None
}

fn pick_best_lrcred_match<'a>(query: &TrackLyricsQuery, results: &'a [Value]) -> Option<&'a Value> {
    if results.is_empty() {
        return None;
    }
    if let Some(ref isrc) = query.isrc {
        let target = isrc.trim().to_ascii_uppercase();
        if !target.is_empty() {
            if let Some(m) = results.iter().find(|r| {
                r.get("isrc")
                    .and_then(Value::as_str)
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case(&target))
            }) {
                return Some(m);
            }
        }
    }

    let q_title = query.title.trim().to_ascii_lowercase();
    let q_artist = query.artist.trim().to_ascii_lowercase();
    let mut best: Option<(&Value, i32)> = None;

    for r in results {
        let has_url = r
            .get("lyricsUrl")
            .and_then(Value::as_str)
            .is_some_and(|s| !s.trim().is_empty());
        if !has_url {
            continue;
        }
        let mut score = 0i32;
        let r_title = r
            .get("track_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();
        let r_artist = r
            .get("artist_name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_ascii_lowercase();

        if r_title == q_title && !q_title.is_empty() {
            score += 50;
        } else if !q_title.is_empty() && (r_title.contains(&q_title) || q_title.contains(&r_title))
        {
            score += 25;
        }

        if r_artist == q_artist && !q_artist.is_empty() {
            score += 40;
        } else if !q_artist.is_empty()
            && (r_artist.contains(&q_artist) || q_artist.contains(&r_artist))
        {
            score += 20;
        }

        if query.duration_secs > 0.0 {
            if let Some(dur) = r.get("duration").and_then(Value::as_f64) {
                let diff = (dur - query.duration_secs).abs();
                if diff <= 2.0 {
                    score += 30;
                } else if diff <= 5.0 {
                    score += 15;
                }
            }
        }

        if best.is_none_or(|(_, bs)| score > bs) {
            best = Some((r, score));
        }
    }

    best.map(|(v, _)| v)
}

async fn fetch_lrcred_once(query: &TrackLyricsQuery, opts: &ParseOptions) -> Option<ParsedLyrics> {
    let q_str = format!("{} {}", query.title.trim(), query.artist.trim())
        .trim()
        .to_owned();
    if q_str.is_empty() {
        return None;
    }

    let resp = EXT_HTTP_CLIENT
        .get(LRCRED_BASE_URL)
        .query(&[("q", q_str.as_str())])
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let data: Value = resp.json().await.ok()?;
    let results = data.get("results").and_then(Value::as_array)?;
    let matched = pick_best_lrcred_match(query, results)?;
    let lyrics_url = matched.get("lyricsUrl").and_then(Value::as_str)?;

    let ttml_resp = EXT_HTTP_CLIENT.get(lyrics_url).send().await.ok()?;
    if !ttml_resp.status().is_success() {
        return None;
    }
    let ttml = ttml_resp.text().await.ok()?;
    let mut parsed = parse_lyrics_with_options(&ttml, opts).ok()?;
    if parsed.lines.is_empty() {
        return None;
    }

    let isrc = matched
        .get("isrc")
        .or_else(|| matched.get("id"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or(query.isrc.as_deref());

    parsed.source_name = Some("lrc.red".to_owned());
    parsed.source_url = Some(match isrc {
        Some(code) => format!("https://lrc.red/s/{code}"),
        None => "https://lrc.red/".to_owned(),
    });
    Some(parsed)
}

async fn fetch_lrcred(query: &TrackLyricsQuery, opts: &ParseOptions) -> Option<ParsedLyrics> {
    if let Some(p) = fetch_lrcred_once(query, opts).await {
        return Some(p);
    }
    if query.is_video {
        let clean = clean_video_title(&query.title);
        if clean != query.title || query.duration_secs > 0.0 {
            let mut q2 = query.clone();
            q2.title = clean;
            q2.duration_secs = 0.0;
            return fetch_lrcred_once(&q2, opts).await;
        }
    }
    None
}

async fn fetch_unison_once(query: &TrackLyricsQuery, opts: &ParseOptions) -> Option<ParsedLyrics> {
    let url = format!("{UNISON_BASE_URL}/lyrics");
    let mut params: Vec<(&str, String)> = vec![
        ("song", query.title.clone()),
        ("artist", query.artist.clone()),
    ];
    if !query.album.is_empty() {
        params.push(("album", query.album.clone()));
    }
    if query.duration_secs > 0.0 {
        params.push(("duration", (query.duration_secs.round() as u64).to_string()));
    }

    let resp = EXT_HTTP_CLIENT.get(&url).query(&params).send().await.ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = resp.text().await.ok()?;
    parse_unison_json(&body, None, opts)
}

async fn fetch_unison(query: &TrackLyricsQuery, opts: &ParseOptions) -> Option<ParsedLyrics> {
    if let Some(p) = fetch_unison_once(query, opts).await {
        return Some(p);
    }
    if query.is_video {
        let clean = clean_video_title(&query.title);
        if clean != query.title || query.duration_secs > 0.0 {
            let mut q2 = query.clone();
            q2.title = clean;
            q2.duration_secs = 0.0;
            return fetch_unison_once(&q2, opts).await;
        }
    }
    None
}

async fn fetch_lrclib_once(query: &TrackLyricsQuery, opts: &ParseOptions) -> Option<ParsedLyrics> {
    let mut params: Vec<(&str, String)> = vec![
        ("artist_name", query.artist.clone()),
        ("track_name", query.title.clone()),
    ];
    if !query.album.is_empty() {
        params.push(("album_name", query.album.clone()));
    }
    if query.duration_secs > 0.0 {
        params.push(("duration", (query.duration_secs.round() as u64).to_string()));
    }

    let resp = EXT_HTTP_CLIENT
        .get(LRCLIB_BASE_URL)
        .query(&params)
        .send()
        .await
        .ok()?;
    if !resp.status().is_success() {
        return None;
    }
    let body = resp.text().await.ok()?;
    parse_lrclib_json(&body, opts)
}

async fn fetch_lrclib(query: &TrackLyricsQuery, opts: &ParseOptions) -> Option<ParsedLyrics> {
    if let Some(p) = fetch_lrclib_once(query, opts).await {
        return Some(p);
    }
    if query.is_video {
        let clean = clean_video_title(&query.title);
        if clean != query.title || query.duration_secs > 0.0 {
            let mut q2 = query.clone();
            q2.title = clean;
            q2.duration_secs = 0.0;
            return fetch_lrclib_once(&q2, opts).await;
        }
    }
    None
}

pub async fn fetch_external_specific(
    provider: &str,
    query: &TrackLyricsQuery,
    custom_kpoe_url: Option<&str>,
    opts: &ParseOptions,
) -> Option<(String, ParsedLyrics)> {
    let p = provider.trim().to_ascii_lowercase();
    let res = match p.as_str() {
        "kpoe" | "lyrics+" => fetch_kpoe(query, None, opts).await,
        "customkpoe" => fetch_kpoe(query, custom_url_or_none(custom_kpoe_url), opts).await,
        "lrcred" | "lrc.red" | "binilyrics" => fetch_lrcred(query, opts).await,
        "unison" => fetch_unison(query, opts).await,
        "lrclib" => fetch_lrclib(query, opts).await,
        _ => None,
    }?;
    Some((p, res))
}

fn custom_url_or_none(s: Option<&str>) -> Option<&str> {
    s.map(str::trim).filter(|v| !v.is_empty())
}

pub async fn fetch_external_best(
    query: &TrackLyricsQuery,
    custom_kpoe_url: Option<&str>,
    opts: &ParseOptions,
) -> Option<(String, ParsedLyrics)> {
    if query.title.trim().is_empty() && query.artist.trim().is_empty() {
        return None;
    }

    let providers = ["kpoe", "lrcred", "unison", "lrclib"];
    let word_providers: HashSet<usize> = [0, 1, 2].into_iter().collect();
    let mut set = JoinSet::new();
    let mut pending: HashSet<usize> = (0..providers.len()).collect();
    let mut results: Vec<Option<(String, ParsedLyrics, u32)>> = vec![None; providers.len()];

    for (priority, &prov) in providers.iter().enumerate() {
        let q = query.clone();
        let o = opts.clone();
        let custom = custom_kpoe_url.map(str::to_owned);
        set.spawn(async move {
            let parsed = fetch_external_specific(prov, &q, custom.as_deref(), &o).await;
            (priority, parsed)
        });
    }

    let pick_best = |results: &[Option<(String, ParsedLyrics, u32)>], pending: &HashSet<usize>| {
        let mut best_idx: Option<usize> = None;
        let mut best_score: u32 = 0;
        for (i, slot) in results.iter().enumerate() {
            if pending.contains(&i) {
                continue;
            }
            if let Some((_, _, sc)) = slot {
                if best_idx.is_none() || *sc > best_score {
                    best_score = *sc;
                    best_idx = Some(i);
                }
            }
        }
        best_idx.map(|i| (i, best_score))
    };

    let mut grace_deadline: Option<Instant> = None;

    loop {
        let next_event = async {
            if let Some(deadline) = grace_deadline {
                tokio::select! {
                    joined = set.join_next() => Some(joined),
                    _ = tokio::time::sleep_until(deadline) => None,
                }
            } else {
                Some(set.join_next().await)
            }
        }
        .await;

        match next_event {
            None => {
                if let Some((best_idx, _)) = pick_best(&results, &pending) {
                    return results[best_idx]
                        .take()
                        .map(|(prov, parsed, _)| (prov, parsed));
                }
                return None;
            }
            Some(None) => {
                if let Some((best_idx, _)) = pick_best(&results, &pending) {
                    return results[best_idx]
                        .take()
                        .map(|(prov, parsed, _)| (prov, parsed));
                }
                return None;
            }
            Some(Some(joined)) => {
                if let Ok((idx, maybe_res)) = joined {
                    pending.remove(&idx);
                    if let Some((prov, parsed)) = maybe_res {
                        let sc = score_lyrics(&parsed);
                        results[idx] = Some((prov, parsed, sc));
                    }
                }
            }
        }

        if pending.is_empty() {
            if let Some((best_idx, _)) = pick_best(&results, &pending) {
                return results[best_idx]
                    .take()
                    .map(|(prov, parsed, _)| (prov, parsed));
            }
            return None;
        }

        if let Some((best_idx, best_score)) = pick_best(&results, &pending) {
            let pending_word_exists = pending.iter().any(|i| word_providers.contains(i));
            if best_score >= 3000 {
                if !pending_word_exists {
                    return results[best_idx]
                        .take()
                        .map(|(prov, parsed, _)| (prov, parsed));
                }
                let blocked_by_earlier = pending
                    .iter()
                    .any(|&i| word_providers.contains(&i) && i < best_idx);
                if best_score >= 3150 && !blocked_by_earlier {
                    return results[best_idx]
                        .take()
                        .map(|(prov, parsed, _)| (prov, parsed));
                }
                if grace_deadline.is_none() {
                    grace_deadline =
                        Some(Instant::now() + Duration::from_millis(SMART_PICKER_GRACE_MS));
                }
            } else if best_score >= 2000 && !pending_word_exists {
                let blocked_by_earlier = pending.iter().any(|&i| i < best_idx);
                if !blocked_by_earlier {
                    return results[best_idx]
                        .take()
                        .map(|(prov, parsed, _)| (prov, parsed));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use amuseic_lyrics::LyricsTiming;

    #[test]
    fn disk_cache_respects_5_hour_ttl() {
        let dir =
            std::env::temp_dir().join(format!("amuseic_ext_cache_test_{}", std::process::id()));
        let path = dir.join("entry.json");
        let entry = CachedLyricsEntry {
            song_id: "123".into(),
            provider: "lrclib".into(),
            parsed: ParsedLyrics {
                timing: LyricsTiming::Line,
                source_name: Some("LRCLIB".into()),
                ..Default::default()
            },
        };

        put_cached_external_disk_at(&path, &entry, 1_000_000);
        let hit = get_cached_external_disk_at(&path, 1_000_000 + EXTERNAL_DISK_CACHE_TTL_SECS - 1);
        assert!(hit.is_some());
        assert_eq!(hit.unwrap().provider, "lrclib");

        let miss = get_cached_external_disk_at(&path, 1_000_000 + EXTERNAL_DISK_CACHE_TTL_SECS);
        assert!(miss.is_none());
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
