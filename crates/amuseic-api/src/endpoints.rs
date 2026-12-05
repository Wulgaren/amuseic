use crate::client::{AmpClient, ApiError};
use crate::query::AmpQuery;
use amuseic_core::artwork::{ArtworkFormat, format_artwork_url, format_artwork_url_js};
use amuseic_core::models::{ArtistCredit, LockupItem, PageData, ShelfSection, TrackItem};
use amuseic_core::resource_map::{ResourceMapper, extract_data_identifiers};
use serde_json::Value;
use std::collections::HashMap;

pub async fn fetch_new_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
) -> Result<PageData, ApiError> {
    let body = fetch_grouping(client, sf, lang, "music").await?;
    let shelves = parse_grouping_shelves(&body);
    Ok(PageData {
        title: "New".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_radio_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
) -> Result<PageData, ApiError> {
    let body = fetch_grouping(client, sf, lang, "radio").await?;
    let mut shelves = parse_grouping_shelves(&body);
    if client.has_user_token().await {
        if let Ok(recent_body) =
            crate::extended_endpoints::fetch_recent_radio_stations(client, lang).await
        {
            let mapper = ResourceMapper::from_response(&recent_body);
            let items: Vec<LockupItem> = extract_data_identifiers(&recent_body)
                .into_iter()
                .filter_map(|ident| {
                    let res = mapper.resource(&ident.id, &ident.resource_type)?;
                    Some(lockup_from_value(res))
                })
                .collect();
            if !items.is_empty() {
                shelves.insert(
                    0,
                    ShelfSection {
                        id: "radio-recently-played".into(),
                        title: "Recently Played".into(),
                        kind: "lockup".into(),
                        items,
                        tracks: Vec::new(),
                        ..Default::default()
                    },
                );
            }
        }
    }
    Ok(PageData {
        title: "Radio".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_grouping_by_id(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let tabs = if client.has_user_token().await {
        "subscriber"
    } else {
        "nonsubscriber"
    };
    let q = AmpQuery::new(lang)
        .param("omit[resource:artists]", "autos")
        .param("include[groupings]", "curator")
        .param("include[editorial-elements]", "children,contents,room")
        .param("include[songs]", "artists,albums")
        .param("include[music-videos]", "artists")
        .param("include[albums]", "artists")
        .param("fields[artists]", "name,url,artwork,editorialArtwork,genreNames,plainEditorialNotes")
        .param("fields[albums]", "name,url,artwork,editorialArtwork,genreNames,artistName,trackCount,contentRating,plainEditorialNotes")
        .param("tabs", tabs)
        .set_art_url(&["c", "f"])
        .add_to_set("extend", &["editorialArtwork", "artistUrl", "plainEditorialNotes"]);

    let body = client
        .get_edge_json(&format!("/v1/editorial/{sf}/groupings/{id}"), &q)
        .await?;
    let mapper = ResourceMapper::from_response(&body);
    let title = mapper
        .resources_for_type("groupings")
        .into_iter()
        .next()
        .map(|g| attr_str(g, "name"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Browse".into());
    let shelves = parse_grouping_shelves(&body);
    Ok(PageData {
        title,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_curator(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("ids[curators]", id)
        .param("ids[apple-curators]", id)
        .param("include", "grouping,playlists")
        .param("extend[apple-curators]", "playlistCount")
        .param("extend[curators]", "playlistCount")
        .param(
            "fields[albums]",
            "artistName,artistUrl,artwork,contentRating,editorialArtwork,name,playParams,releaseDate,url",
        )
        .add_to_set("extend", &["editorialArtwork"]);

    let body = client.get_json(&format!("/v1/catalog/{sf}"), &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let curator = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| {
            mapper
                .resources_for_type("apple-curators")
                .into_iter()
                .next()
        })
        .or_else(|| mapper.resources_for_type("curators").into_iter().next());

    let title = curator
        .map(|c| {
            let kind = attr_str(c, "kind");
            if kind == "Show" {
                attr_str(c, "name")
            } else {
                let short = attr_str(c, "shortName");
                if !short.is_empty() {
                    short
                } else {
                    attr_str(c, "name")
                }
            }
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Curator".into());

    let mut shelves = parse_grouping_shelves(&body);

    if shelves.is_empty() {
        if let Some(gid) = curator
            .and_then(|c| c.pointer("/relationships/grouping/data/0/id"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            if let Ok(gp) = fetch_grouping_by_id(client, sf, lang, gid).await {
                shelves = gp.shelves;
            }
        }
    }

    if shelves.is_empty() {
        if let Some(c) = curator {
            let playlists: Vec<LockupItem> = mapper
                .related(c, "playlists")
                .into_iter()
                .map(lockup_from_value)
                .filter(|l| !l.title.is_empty())
                .collect();
            if !playlists.is_empty() {
                shelves.push(ShelfSection {
                    id: format!("curator-playlists-{id}"),
                    title: "Playlists".into(),
                    kind: "lockup".into(),
                    items: playlists,
                    ..Default::default()
                });
            }
        }
    }

    let artwork_url = curator
        .map(|c| lockup_artwork_from_value(c, "curators"))
        .unwrap_or_default();
    let editorial_notes = curator
        .and_then(|c| {
            c.pointer("/attributes/editorialNotes/standard")
                .or_else(|| c.pointer("/attributes/editorialNotes/short"))
                .and_then(Value::as_str)
        })
        .unwrap_or("")
        .to_owned();
    let share_url = curator.map(|c| attr_str(c, "url")).unwrap_or_default();
    let subtitle = curator
        .map(|c| attr_str(c, "kind"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Curator".into());

    Ok(PageData {
        title,
        subtitle,
        artwork_url,
        editorial_notes,
        resource_id: id.to_owned(),
        resource_kind: "curators".into(),
        share_url,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_station_detail(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "radio-show,events,curator")
        .param("meta[stations]", "inflectionPoints")
        .param("extend[stations]", "airTime,supportsAirTimeUpdates")
        .set_art_url(&["c", "f"])
        .add_to_set("extend", &["editorialArtwork", "editorialVideo"]);
    let body = client
        .get_json(&format!("/v1/catalog/{sf}/stations/{id}"), &q)
        .await?;
    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let station = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/catalog/{sf}/stations/{id}")))?;

    let (bg_color, is_dark_ambient) = bg_color_and_dark(station);
    let video_url =
        editorial_video_from_value(station, &["motionDetailSquare"]).unwrap_or_default();
    let video_url_mobile =
        editorial_video_from_value(station, &["motionDetailTall", "motionDetailSquare"])
            .unwrap_or_default();
    let is_live = station
        .pointer("/attributes/isLive")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let mut shelves = Vec::new();
    let event_items: Vec<LockupItem> = mapper
        .related(station, "events")
        .into_iter()
        .filter_map(|ev| {
            let l = lockup_from_value(ev);
            if l.title.is_empty() { None } else { Some(l) }
        })
        .collect();
    if !event_items.is_empty() {
        shelves.push(ShelfSection {
            id: format!("station-events-{id}"),
            title: "Schedule & Episodes".into(),
            kind: "lockup".into(),
            items: event_items,
            tracks: Vec::new(),
            ..Default::default()
        });
    }
    let show_items: Vec<LockupItem> = mapper
        .related(station, "radio-show")
        .into_iter()
        .filter_map(|sh| {
            let l = lockup_from_value(sh);
            if l.title.is_empty() { None } else { Some(l) }
        })
        .collect();
    if !show_items.is_empty() {
        shelves.push(ShelfSection {
            id: format!("station-shows-{id}"),
            title: "Radio Shows".into(),
            kind: "lockup".into(),
            items: show_items,
            tracks: Vec::new(),
            ..Default::default()
        });
    }

    let tracks = if shelves.is_empty() && !is_live && client.has_user_token().await {
        fetch_station_next_tracks(client, lang, id)
            .await
            .unwrap_or_default()
    } else {
        Vec::new()
    };

    Ok(PageData {
        title: attr_str(station, "name"),
        subtitle: station
            .pointer("/attributes/editorialNotes/tagline")
            .and_then(Value::as_str)
            .unwrap_or("Apple Music Radio")
            .to_owned(),
        artwork_url: detail_static_artwork(station, 600),
        video_url,
        video_url_mobile,
        bg_color,
        is_dark_ambient,
        editorial_notes: station
            .pointer("/attributes/editorialNotes/standard")
            .or_else(|| station.pointer("/attributes/editorialNotes/short"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        genre: if is_live {
            "Live Radio".into()
        } else {
            "Apple Music Station".into()
        },
        resource_id: id.to_owned(),
        resource_kind: "stations".into(),
        share_url: attr_str(station, "url"),
        shelves,
        tracks,
        ..Default::default()
    })
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct SongLyricsPayload {
    pub song_id: String,
    pub ttml: String,
    pub is_syllable_synced: bool,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct LyricsSnippetPayload {
    pub song_id: String,
    pub song_name: String,
    pub artist_name: String,
    pub album_name: String,
    pub artwork_url: String,
    pub share_url: String,
    pub snippet_lines: Vec<String>,
    pub start_ms: u64,
    pub end_ms: u64,
}

fn extract_xml_section<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}");
    let close = format!("</{tag}>");
    let start = xml.find(&open)?;
    let end = xml[start..].find(&close)? + start + close.len();
    Some(&xml[start..end])
}

fn pick_localized_ttml(attrs: &Value, lang: &str) -> Option<String> {
    let norm = lang.trim().to_ascii_lowercase();
    let base_lang = norm.split(['-', '_']).next().unwrap_or(&norm);

    let score_ttml = |xml: &str, key_lang: Option<&str>| -> i32 {
        if !xml.contains("<tt") {
            return -10;
        }
        let mut s = 0i32;
        if xml.contains("<transliterations") {
            s += 8;
        }
        if xml.contains("Latn") || xml.contains("latn") {
            s += 2;
        }
        if xml.contains("<translations") {
            s += 4;
        }
        if let Some(kl) = key_lang {
            let kl_low = kl.to_ascii_lowercase();
            if kl_low == norm {
                s += 3;
            } else if kl_low.starts_with(base_lang) {
                s += 2;
            } else if kl_low.starts_with("en") {
                s += 1;
            }
        }
        s
    };

    let mut candidates: Vec<(i32, String)> = Vec::new();
    if let Some(b) = attrs
        .get("ttml")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        candidates.push((score_ttml(b, None), b.to_owned()));
    }

    match attrs.get("ttmlLocalizations") {
        Some(Value::String(s)) if !s.trim().is_empty() => {
            let trimmed = s.trim();
            candidates.push((score_ttml(trimmed, Some(&norm)), trimmed.to_owned()));
        }
        Some(Value::Object(map)) => {
            for (k, v) in map {
                if let Some(s) = v.as_str().map(str::trim).filter(|s| !s.is_empty()) {
                    candidates.push((score_ttml(s, Some(k)), s.to_owned()));
                }
            }
        }
        _ => {}
    }

    if candidates.is_empty() {
        return None;
    }

    candidates.sort_by(|a, b| b.0.cmp(&a.0));
    let mut best = candidates[0].1.clone();

    for tag in ["transliterations", "translations"] {
        let open_needle = format!("<{tag}");
        if !best.contains(&open_needle) {
            if let Some(block) = candidates
                .iter()
                .skip(1)
                .find_map(|(_, xml)| extract_xml_section(xml, tag))
            {
                if let Some(ins) = best.find("</iTunesMetadata>") {
                    best.insert_str(ins, block);
                } else if let Some(ins) = best.find("</metadata>") {
                    best.insert_str(ins, &format!("<iTunesMetadata>{block}</iTunesMetadata>"));
                }
            }
        }
    }

    Some(best)
}

fn extract_ttml_from_lyrics_response(body: &Value, lang: &str) -> Option<String> {
    if let Some(attrs) = body.pointer("/data/0/attributes") {
        if let Some(t) = pick_localized_ttml(attrs, lang) {
            return Some(t);
        }
    }
    let mapper = ResourceMapper::from_response(body);
    for rtype in ["syllable-lyrics", "lyrics"] {
        for v in mapper.resources_for_type(rtype) {
            if let Some(attrs) = v.get("attributes") {
                if let Some(t) = pick_localized_ttml(attrs, lang) {
                    return Some(t);
                }
            }
        }
    }
    None
}

fn derive_lyrics_script_param(lang: &str) -> String {
    let trimmed = lang.trim();
    if trimmed.is_empty() {
        return "en-Latn".to_owned();
    }
    let parts: Vec<&str> = trimmed
        .split(['-', '_'])
        .filter(|p| !p.is_empty())
        .collect();
    let base = parts.first().copied().unwrap_or("en").to_ascii_lowercase();
    if let Some(&sc) = parts.get(1) {
        if sc.len() == 4 && sc.chars().all(|c| c.is_ascii_alphabetic()) {
            let mut chars = sc.chars();
            let cap = chars.next().unwrap().to_ascii_uppercase().to_string()
                + &chars.as_str().to_ascii_lowercase();
            return format!("{base}-{cap}");
        }
    }
    let script = match base.as_str() {
        "ja" => "Jpan",
        "ko" => "Kore",
        "zh" => {
            if parts.iter().any(|p| {
                p.eq_ignore_ascii_case("tw")
                    || p.eq_ignore_ascii_case("hk")
                    || p.eq_ignore_ascii_case("mo")
            }) {
                "Hant"
            } else {
                "Hans"
            }
        }
        "ru" | "uk" | "bg" | "sr" | "be" | "kk" | "mn" => "Cyrl",
        "ar" | "fa" | "ur" => "Arab",
        "he" | "iw" => "Hebr",
        "el" => "Grek",
        "th" => "Thai",
        "hi" | "mr" | "ne" => "Deva",
        "bn" => "Beng",
        "ta" => "Taml",
        "te" => "Telu",
        "kn" => "Knda",
        "ml" => "Mlym",
        "gu" => "Gujr",
        "pa" => "Guru",
        _ => "Latn",
    };
    if script == "Latn" {
        "en-Latn".to_owned()
    } else {
        format!("{base}-{script}")
    }
}

pub async fn fetch_song_lyrics(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    song_id: &str,
) -> Result<SongLyricsPayload, ApiError> {
    let mut catalog_id = song_id.trim().to_owned();
    if catalog_id.starts_with("i.") {
        let q = AmpQuery::new(lang).param("include", "catalog");
        if let Ok(lib_body) = client
            .get_json(&format!("/v1/me/library/songs/{catalog_id}"), &q)
            .await
        {
            if let Some(cid) = lib_body
                .pointer("/data/0/relationships/catalog/data/0/id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    ResourceMapper::from_response(&lib_body)
                        .resources_for_type("songs")
                        .first()
                        .and_then(|s| s.get("id").and_then(Value::as_str))
                        .map(str::to_owned)
                })
            {
                catalog_id = cid;
            }
        }
    }

    let script_param = derive_lyrics_script_param(lang);
    let q = AmpQuery::new(lang)
        .without_format_map()
        .without_art_url()
        .param("l[lyrics]", lang)
        .param("l[script]", &script_param)
        .add_to_set("extend", &["ttmlLocalizations"]);
    if let Ok(syl) = client
        .get_json(
            &format!("/v1/catalog/{sf}/songs/{catalog_id}/syllable-lyrics"),
            &q,
        )
        .await
    {
        if let Some(ttml) = extract_ttml_from_lyrics_response(&syl, lang) {
            return Ok(SongLyricsPayload {
                song_id: catalog_id,
                ttml,
                is_syllable_synced: true,
            });
        }
    }

    let lyr = client
        .get_json(&format!("/v1/catalog/{sf}/songs/{catalog_id}/lyrics"), &q)
        .await?;
    let ttml = extract_ttml_from_lyrics_response(&lyr, lang).ok_or_else(|| {
        ApiError::EmptyBody(format!("/v1/catalog/{sf}/songs/{catalog_id}/lyrics"))
    })?;
    Ok(SongLyricsPayload {
        song_id: catalog_id,
        ttml,
        is_syllable_synced: false,
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct SectionMetric {
    pub beginning: Option<f64>,
    pub ending: Option<f64>,
    pub main: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct LoudnessSection {
    pub value: Option<f64>,
    pub peak: Option<f64>,
    pub range: Option<f64>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AudioLoudness {
    pub beginning: LoudnessSection,
    pub ending: LoudnessSection,
    pub main: LoudnessSection,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MusicalKey {
    pub tonic: String,
    pub mode: String,
}

impl MusicalKey {
    pub fn camelot(&self) -> Option<(u8, bool)> {
        let is_major = match self.mode.trim().to_ascii_lowercase().as_str() {
            "major" | "maj" => true,
            "minor" | "min" => false,
            _ => return None,
        };
        let norm = self
            .tonic
            .trim()
            .replace('♯', "#")
            .replace('♭', "b")
            .to_ascii_uppercase();
        let num = if is_major {
            match norm.as_str() {
                "B" | "CB" => 1,
                "F#" | "GB" => 2,
                "C#" | "DB" => 3,
                "G#" | "AB" => 4,
                "D#" | "EB" => 5,
                "A#" | "BB" => 6,
                "F" | "E#" => 7,
                "C" | "B#" => 8,
                "G" => 9,
                "D" => 10,
                "A" => 11,
                "E" | "FB" => 12,
                _ => return None,
            }
        } else {
            match norm.as_str() {
                "G#" | "AB" => 1,
                "D#" | "EB" => 2,
                "A#" | "BB" => 3,
                "F" | "E#" => 4,
                "C" | "B#" => 5,
                "G" => 6,
                "D" => 7,
                "A" => 8,
                "E" | "FB" => 9,
                "B" | "CB" => 10,
                "F#" | "GB" => 11,
                "C#" | "DB" => 12,
                _ => return None,
            }
        };
        Some((num, is_major))
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioKey {
    pub beginning: Option<MusicalKey>,
    pub ending: Option<MusicalKey>,
    pub main: Option<MusicalKey>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct AudioBpm {
    pub beginning: Option<f64>,
    pub ending: Option<f64>,
    pub main: Option<f64>,
    pub percent_deviation: Option<f64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AudioBeats {
    pub bars_ms: Vec<u64>,
    pub beats_ms: Vec<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Default)]
pub enum VocalStrength {
    #[default]
    VeryLow,
    Low,
    Medium,
    High,
    VeryHigh,
}

impl VocalStrength {
    fn from_api_str(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "very-high" | "very_high" | "veryhigh" => Self::VeryHigh,
            "high" => Self::High,
            "medium" | "moderate" => Self::Medium,
            "low" => Self::Low,
            _ => Self::VeryLow,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VocalActivitySpan {
    pub start_ms: u64,
    pub end_ms: u64,
    pub strength: VocalStrength,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CrossfadeCurveHint {
    #[default]
    EqualPower,
    SmoothDip,
    SoftIntro,
    NaturalOutro,
    NaturalOverlap,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AutomaticCrossfadePlan {
    pub duration_ms: u64,
    pub start_at_ms: Option<u64>,
    pub next_entry_offset_ms: u64,
    pub curve: CrossfadeCurveHint,
    pub out_curve_exp: f32,
    pub in_curve_exp: f32,
    pub in_fade_ratio: f32,
    pub bass_swap: f32,
    pub next_rel_gain: f32,
}

impl Default for AutomaticCrossfadePlan {
    fn default() -> Self {
        Self {
            duration_ms: 0,
            start_at_ms: None,
            next_entry_offset_ms: 0,
            curve: CrossfadeCurveHint::EqualPower,
            out_curve_exp: 1.0,
            in_curve_exp: 1.0,
            in_fade_ratio: 0.0,
            bass_swap: 0.75,
            next_rel_gain: 1.0,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct AudioAnalysisPayload {
    pub song_id: String,
    pub acousticness: SectionMetric,
    pub danceability: SectionMetric,
    pub energy: SectionMetric,
    pub melodicness: SectionMetric,
    pub valence: SectionMetric,
    pub bpm: AudioBpm,
    pub key: AudioKey,
    pub loudness: AudioLoudness,
    pub beats: AudioBeats,
    pub vocal_activity: Vec<VocalActivitySpan>,
    pub loudness_db: Option<f64>,
    pub tempo_bpm: Option<f64>,
}

impl AudioAnalysisPayload {
    pub fn ending_bar_ms(&self) -> u64 {
        if self.beats.bars_ms.len() >= 2 {
            let mut intervals: Vec<u64> = self
                .beats
                .bars_ms
                .windows(2)
                .rev()
                .take(6)
                .filter_map(|w| {
                    let d = w[1].saturating_sub(w[0]);
                    (800..=5000).contains(&d).then_some(d)
                })
                .collect();
            if !intervals.is_empty() {
                intervals.sort_unstable();
                return intervals[intervals.len() / 2];
            }
        }
        let bpm = self
            .bpm
            .ending
            .or(self.bpm.main)
            .filter(|v| v.is_finite() && *v >= 40.0 && *v <= 240.0)
            .unwrap_or(110.0);
        ((240_000.0 / bpm).round() as u64).clamp(1200, 4000)
    }

    pub fn last_prominent_vocal_end_ms(&self, effective_end_ms: u64) -> Option<u64> {
        let mut last_strong_end: Option<u64> = None;
        for span in &self.vocal_activity {
            if span.end_ms > effective_end_ms.saturating_add(1500) {
                continue;
            }
            let is_prominent = span.strength >= VocalStrength::High
                || (span.strength == VocalStrength::Medium
                    && effective_end_ms.saturating_sub(span.end_ms) <= 18_000);
            if is_prominent {
                last_strong_end = Some(last_strong_end.map_or(span.end_ms, |prev| prev.max(span.end_ms)));
            }
        }
        let mut vocal_end = last_strong_end?;
        for span in &self.vocal_activity {
            if span.strength == VocalStrength::Low
                && span.start_ms >= vocal_end.saturating_sub(250)
                && span.start_ms <= vocal_end.saturating_add(600)
                && span.end_ms > vocal_end
            {
                vocal_end = span.end_ms;
            }
        }
        Some(vocal_end.min(effective_end_ms))
    }

    pub fn first_prominent_vocal_start_ms(&self) -> Option<u64> {
        self.vocal_activity
            .iter()
            .filter(|s| {
                s.strength >= VocalStrength::High
                    || (s.strength == VocalStrength::Medium && s.start_ms <= 15_000)
            })
            .map(|s| s.start_ms)
            .min()
    }

    pub fn compute_automatic_crossfade_plan(
        &self,
        track_duration_ms: u64,
        next: Option<&AudioAnalysisPayload>,
    ) -> AutomaticCrossfadePlan {
        let bar_ms = self.ending_bar_ms();
        let last_bar_end = self
            .beats
            .bars_ms
            .last()
            .copied()
            .map(|b| b.saturating_add(bar_ms))
            .unwrap_or(0);
        let effective_end_ms = if track_duration_ms > 0 {
            track_duration_ms
        } else {
            last_bar_end
        };

        if effective_end_ms < 20_000 {
            return AutomaticCrossfadePlan::default();
        }

        let outro_vocal_end_ms = self.last_prominent_vocal_end_ms(effective_end_ms);
        let outro_instrumental_ms = outro_vocal_end_ms
            .map(|ve| effective_end_ms.saturating_sub(ve))
            .unwrap_or(effective_end_ms.min(8_000));

        if outro_instrumental_ms < 1800 {
            return AutomaticCrossfadePlan::default();
        }

        let next_vocal_start_ms = next.and_then(|n| n.first_prominent_vocal_start_ms());
        let next_immediate_vocals = next_vocal_start_ms.is_some_and(|s| s < 2000);

        let main_db_a = self.loudness.main.value.or(self.loudness_db);
        let end_db_a = self.loudness.ending.value.or(main_db_a);
        let end_range_a = self.loudness.ending.range.unwrap_or(0.0);
        let energy_a = self.energy.ending.or(self.energy.main).unwrap_or(0.5);
        let outro_db_drop = match (main_db_a, end_db_a) {
            (Some(m), Some(e)) => m - e,
            _ => 0.0,
        };
        let outro_fades_naturally =
            (outro_db_drop >= 1.8 || end_range_a >= 5.5) && energy_a <= 0.65;
        let outro_is_cold_ending = !outro_fades_naturally
            && outro_db_drop <= 1.5
            && energy_a >= 0.55
            && end_range_a < 5.0
            && outro_instrumental_ms < 2800;

        if outro_is_cold_ending {
            return AutomaticCrossfadePlan::default();
        }

        let (intro_is_soft, loudness_jump_db, energy_b, acoustic_b, dance_b) =
            if let Some(n) = next {
                let main_db_b = n.loudness.main.value.or(n.loudness_db);
                let beg_db_b = n.loudness.beginning.value.or(main_db_b);
                let beg_energy_b = n.energy.beginning.or(n.energy.main).unwrap_or(0.5);
                let db_drop_b = match (main_db_b, beg_db_b) {
                    (Some(m), Some(b)) => m - b,
                    _ => 0.0,
                };
                let soft = !next_immediate_vocals
                    && (db_drop_b >= 3.0 || beg_energy_b < 0.42);
                let jump = match (end_db_a, beg_db_b) {
                    (Some(ea), Some(bb)) => (ea - bb).abs(),
                    _ => 0.0,
                };
                (
                    soft,
                    jump,
                    beg_energy_b,
                    n.acousticness.beginning.or(n.acousticness.main).unwrap_or(0.0),
                    n.danceability.beginning.or(n.danceability.main).unwrap_or(0.5),
                )
            } else {
                (false, 0.0, 0.5, 0.0, 0.5)
            };

        let acoustic_a = self.acousticness.ending.or(self.acousticness.main).unwrap_or(0.0);
        let dance_a = self.danceability.ending.or(self.danceability.main).unwrap_or(0.5);
        let energy_diff = (energy_a - energy_b).abs();

        let bpm_a = self.bpm.ending.or(self.bpm.main);
        let bpm_b = next.and_then(|n| n.bpm.beginning.or(n.bpm.main));
        let mut bpm_tight = false;
        let mut bpm_compatible = false;
        let mut tempo_clash = false;
        if let (Some(t1), Some(t2)) = (bpm_a, bpm_b) {
            if t1 > 30.0 && t2 > 30.0 {
                let ratio = (t1 / t2).max(t2 / t1);
                let half_or_double = (ratio - 2.0).abs() <= 0.10;
                if ratio <= 1.06 || (ratio - 2.0).abs() <= 0.06 {
                    bpm_tight = true;
                    bpm_compatible = true;
                } else if ratio <= 1.12 || half_or_double {
                    bpm_compatible = true;
                } else if ratio > 1.28 {
                    tempo_clash = true;
                }
            }
        }
        let steady_tempo = self.bpm.percent_deviation.unwrap_or(0.0) <= 4.0
            && next.and_then(|n| n.bpm.percent_deviation).unwrap_or(0.0) <= 4.0;

        let key_a = self.key.ending.as_ref().or(self.key.main.as_ref());
        let key_b = next.and_then(|n| n.key.beginning.as_ref().or(n.key.main.as_ref()));
        let mut harmonic_match = false;
        let mut harmonic_clash = false;
        if let (Some(ka), Some(kb)) = (
            key_a.and_then(MusicalKey::camelot),
            key_b.and_then(MusicalKey::camelot),
        ) {
            let diff = ka.0.abs_diff(kb.0);
            let dist = diff.min(12 - diff);
            if (dist == 0) || (dist == 1 && ka.1 == kb.1) {
                harmonic_match = true;
            } else if dist >= 5 {
                harmonic_clash = true;
            }
        }

        if !outro_fades_naturally {
            if tempo_clash || harmonic_clash || energy_diff > 0.38 || loudness_jump_db > 7.0 {
                return AutomaticCrossfadePlan::default();
            }
            if (acoustic_a >= 0.85 || acoustic_b >= 0.85) && energy_diff > 0.28 {
                return AutomaticCrossfadePlan::default();
            }
        }

        let dj_blend_ready = !outro_fades_naturally
            && bpm_tight
            && harmonic_match
            && steady_tempo
            && !next_immediate_vocals
            && outro_instrumental_ms >= 5000
            && next_vocal_start_ms.map_or(true, |s| s >= 5000)
            && dance_a >= 0.55
            && dance_b >= 0.55;

        let use_natural_overlap = outro_fades_naturally
            || (energy_a < 0.50 && outro_instrumental_ms >= 2200 && !dj_blend_ready);

        let mut target_ms = if dj_blend_ready {
            (bar_ms * 3).clamp(4500, 8000)
        } else if use_natural_overlap {
            if next_immediate_vocals {
                bar_ms.clamp(1800, 2800)
            } else {
                (bar_ms * 2).clamp(2400, 4200)
            }
        } else if bpm_compatible && !next_immediate_vocals {
            (bar_ms * 2).clamp(2400, 4500)
        } else {
            bar_ms.clamp(1800, 3000)
        };

        if let Some(intro_voc_ms) = next_vocal_start_ms {
            if !next_immediate_vocals {
                target_ms = target_ms.min(intro_voc_ms.saturating_add(400).max(1800));
            }
        }
        target_ms = target_ms.min(outro_instrumental_ms).clamp(1500, 8500);

        let safe_end_ms = effective_end_ms.saturating_sub(250);
        let vocal_safe_floor = outro_vocal_end_ms.unwrap_or(0);
        let end_aligned_start = safe_end_ms.saturating_sub(target_ms).max(vocal_safe_floor);

        let mut start_at_ms = if !self.beats.bars_ms.is_empty() && !use_natural_overlap {
            let max_snap = bar_ms / 2;
            self.beats
                .bars_ms
                .iter()
                .copied()
                .filter(|&b| b >= vocal_safe_floor && b.saturating_add(1500) <= safe_end_ms)
                .min_by_key(|&b| b.abs_diff(end_aligned_start))
                .filter(|&b| b.abs_diff(end_aligned_start) <= max_snap)
                .unwrap_or(end_aligned_start)
        } else {
            end_aligned_start
        };

        if dj_blend_ready {
            if let Some(n) = next {
                if let Some(&b0) = n.beats.bars_ms.first().or_else(|| n.beats.beats_ms.first()) {
                    if b0 > 60 && b0 <= 2200 {
                        let aligned = start_at_ms.saturating_sub(b0);
                        if aligned >= vocal_safe_floor {
                            start_at_ms = aligned;
                        }
                    }
                }
            }
        }

        let final_duration_ms = safe_end_ms.saturating_sub(start_at_ms).clamp(1200, 8500);

        let curve = if use_natural_overlap {
            CrossfadeCurveHint::NaturalOverlap
        } else if intro_is_soft {
            CrossfadeCurveHint::SoftIntro
        } else {
            CrossfadeCurveHint::EqualPower
        };

        let out_curve_exp: f32 = if use_natural_overlap {
            1.0
        } else if next_immediate_vocals || energy_a >= 0.65 {
            1.25
        } else {
            1.0
        };

        let in_fade_ratio: f32 = if use_natural_overlap || next_immediate_vocals || intro_is_soft {
            0.0
        } else if dj_blend_ready {
            0.55
        } else if energy_a >= 0.62 && energy_b >= 0.62 {
            0.40
        } else if bpm_compatible && harmonic_match {
            0.35
        } else {
            0.0
        };

        let bass_swap: f32 = if use_natural_overlap {
            0.0
        } else if dj_blend_ready {
            0.85
        } else if in_fade_ratio > 0.01 {
            0.60
        } else {
            0.0
        };

        AutomaticCrossfadePlan {
            duration_ms: final_duration_ms,
            start_at_ms: Some(start_at_ms),
            next_entry_offset_ms: 0,
            curve,
            out_curve_exp,
            in_curve_exp: 1.0,
            in_fade_ratio,
            bass_swap,
            next_rel_gain: 1.0,
        }
    }

    pub fn compute_automatic_crossfade_ms(
        &self,
        track_duration_ms: u64,
        next: Option<&AudioAnalysisPayload>,
    ) -> u64 {
        self.compute_automatic_crossfade_plan(track_duration_ms, next)
            .duration_ms
    }
}

fn parse_section_metric(attrs: &Value, key: &str) -> SectionMetric {
    let Some(obj) = attrs.get(key) else {
        return SectionMetric::default();
    };
    if let Some(flat) = obj.as_f64().filter(|v| v.is_finite()) {
        return SectionMetric {
            beginning: Some(flat),
            ending: Some(flat),
            main: Some(flat),
        };
    }
    SectionMetric {
        beginning: obj.get("beginning").and_then(Value::as_f64).filter(|v| v.is_finite()),
        ending: obj.get("ending").and_then(Value::as_f64).filter(|v| v.is_finite()),
        main: obj.get("main").and_then(Value::as_f64).filter(|v| v.is_finite()),
    }
}

fn parse_loudness_section(v: Option<&Value>) -> LoudnessSection {
    let Some(obj) = v else {
        return LoudnessSection::default();
    };
    if let Some(flat) = obj.as_f64().filter(|x| x.is_finite()) {
        return LoudnessSection {
            value: Some(flat),
            peak: None,
            range: None,
        };
    }
    LoudnessSection {
        value: obj.get("value").and_then(Value::as_f64).filter(|x| x.is_finite()),
        peak: obj.get("peak").and_then(Value::as_f64).filter(|x| x.is_finite()),
        range: obj.get("range").and_then(Value::as_f64).filter(|x| x.is_finite()),
    }
}

fn parse_musical_key(v: Option<&Value>) -> Option<MusicalKey> {
    let obj = v?.as_object()?;
    let tonic = obj.get("tonic").and_then(Value::as_str)?.trim().to_owned();
    let mode = obj.get("mode").and_then(Value::as_str)?.trim().to_owned();
    if tonic.is_empty() || mode.is_empty() {
        return None;
    }
    Some(MusicalKey { tonic, mode })
}

fn parse_u64_ms_array(v: Option<&Value>) -> Vec<u64> {
    let Some(arr) = v.and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            item.as_u64()
                .or_else(|| item.as_f64().filter(|x| x.is_finite() && *x >= 0.0).map(|x| x.round() as u64))
        })
        .collect()
}

pub fn parse_audio_analysis_response(body: &Value, song_id: &str) -> AudioAnalysisPayload {
    let attrs = body
        .pointer("/data/0/attributes")
        .or_else(|| body.pointer("/results/data/0/attributes"))
        .unwrap_or(&Value::Null);

    let acousticness = parse_section_metric(attrs, "acousticness");
    let danceability = parse_section_metric(attrs, "danceability");
    let energy = parse_section_metric(attrs, "energy");
    let melodicness = parse_section_metric(attrs, "melodicness");
    let valence = parse_section_metric(attrs, "valence");

    let bpm_obj = attrs.get("bpm");
    let bpm = if let Some(flat) = bpm_obj.and_then(Value::as_f64).filter(|v| v.is_finite()) {
        AudioBpm {
            beginning: Some(flat),
            ending: Some(flat),
            main: Some(flat),
            percent_deviation: None,
        }
    } else if let Some(obj) = bpm_obj {
        AudioBpm {
            beginning: obj.get("beginning").and_then(Value::as_f64).filter(|v| v.is_finite()),
            ending: obj.get("ending").and_then(Value::as_f64).filter(|v| v.is_finite()),
            main: obj.get("main").and_then(Value::as_f64).filter(|v| v.is_finite()),
            percent_deviation: obj
                .get("percentDeviation")
                .and_then(Value::as_f64)
                .filter(|v| v.is_finite()),
        }
    } else {
        let flat = attrs.get("tempo").and_then(Value::as_f64).filter(|v| v.is_finite());
        AudioBpm {
            beginning: flat,
            ending: flat,
            main: flat,
            percent_deviation: None,
        }
    };

    let key_obj = attrs.get("key");
    let key = AudioKey {
        beginning: parse_musical_key(key_obj.and_then(|o| o.get("beginning"))),
        ending: parse_musical_key(key_obj.and_then(|o| o.get("ending"))),
        main: parse_musical_key(key_obj.and_then(|o| o.get("main"))),
    };

    let loud_obj = attrs.get("loudness");
    let loudness = if let Some(flat) = loud_obj.and_then(Value::as_f64).filter(|v| v.is_finite()) {
        let sec = LoudnessSection {
            value: Some(flat),
            peak: None,
            range: None,
        };
        AudioLoudness {
            beginning: sec,
            ending: sec,
            main: sec,
        }
    } else if let Some(obj) = loud_obj {
        AudioLoudness {
            beginning: parse_loudness_section(obj.get("beginning")),
            ending: parse_loudness_section(obj.get("ending")),
            main: parse_loudness_section(obj.get("main")),
        }
    } else {
        let flat = attrs
            .get("integratedLoudness")
            .and_then(Value::as_f64)
            .filter(|v| v.is_finite());
        let sec = LoudnessSection {
            value: flat,
            peak: None,
            range: None,
        };
        AudioLoudness {
            beginning: sec,
            ending: sec,
            main: sec,
        }
    };

    let beats_obj = attrs.get("beats");
    let beats = AudioBeats {
        bars_ms: parse_u64_ms_array(beats_obj.and_then(|o| o.get("barsInMilliseconds"))),
        beats_ms: parse_u64_ms_array(beats_obj.and_then(|o| o.get("beatsInMilliseconds"))),
    };

    let vocal_activity = attrs
        .get("vocalActivity")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|item| {
                    let start_ms = item.get("startInMilliseconds").and_then(Value::as_u64)?;
                    let end_ms = item.get("endInMilliseconds").and_then(Value::as_u64)?;
                    let strength = item
                        .get("strength")
                        .and_then(Value::as_str)
                        .map(VocalStrength::from_api_str)
                        .unwrap_or_default();
                    Some(VocalActivitySpan {
                        start_ms,
                        end_ms,
                        strength,
                    })
                })
                .collect()
        })
        .unwrap_or_default();

    let loudness_db = loudness
        .main
        .value
        .or(loudness.ending.value)
        .or(loudness.beginning.value);
    let tempo_bpm = bpm.main.or(bpm.ending).or(bpm.beginning);

    AudioAnalysisPayload {
        song_id: song_id.to_owned(),
        acousticness,
        danceability,
        energy,
        melodicness,
        valence,
        bpm,
        key,
        loudness,
        beats,
        vocal_activity,
        loudness_db,
        tempo_bpm,
    }
}

pub async fn fetch_song_audio_analysis(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    song_id: &str,
) -> Result<AudioAnalysisPayload, ApiError> {
    let mut catalog_id = song_id.trim().to_owned();
    if catalog_id.starts_with("i.") {
        let q = AmpQuery::new(lang).param("include", "catalog");
        if let Ok(lib_body) = client
            .get_json(&format!("/v1/me/library/songs/{catalog_id}"), &q)
            .await
        {
            if let Some(cid) = lib_body
                .pointer("/data/0/relationships/catalog/data/0/id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    ResourceMapper::from_response(&lib_body)
                        .resources_for_type("songs")
                        .first()
                        .and_then(|s| s.get("id").and_then(Value::as_str))
                        .map(str::to_owned)
                })
            {
                catalog_id = cid;
            }
        }
    }

    let q = AmpQuery::new(lang).without_format_map().without_art_url();
    let body = client
        .get_json(
            &format!("/v1/catalog/{sf}/audio-analysis/{catalog_id}"),
            &q,
        )
        .await?;

    Ok(parse_audio_analysis_response(&body, &catalog_id))
}

fn parse_lyrics_snippet_response(
    body: &Value,
    song_id: &str,
    start_ms: u64,
    end_ms: u64,
) -> LyricsSnippetPayload {
    let album = body.pointer("/results/album").unwrap_or(&Value::Null);
    let song = body.pointer("/data/0").unwrap_or(&Value::Null);
    let primary = if !song.is_null() { song } else { album };
    let song_name = attr_str(primary, "name");
    let artist_name = attr_str(primary, "artistName");
    let album_name = if !album.is_null() {
        attr_str(album, "name")
    } else {
        attr_str(song, "albumName")
    };
    let raw_album_url = attr_str(album, "url");
    let share_url = if !raw_album_url.is_empty() {
        let sep = if raw_album_url.contains('?') {
            '&'
        } else {
            '?'
        };
        format!("{raw_album_url}{sep}i={song_id}")
    } else {
        attr_str(song, "url")
    };
    let artwork_url = if !album.is_null() {
        artwork_from_value(album, 300)
    } else {
        artwork_from_value(song, 300)
    };
    let snippet_lines = match body.pointer("/results/text") {
        Some(Value::String(s)) => s.lines().map(str::to_owned).collect(),
        Some(Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| {
                v.as_str()
                    .or_else(|| v.get("text").and_then(Value::as_str))
                    .map(str::to_owned)
            })
            .collect(),
        _ => body
            .pointer("/meta/snippet/lines")
            .or_else(|| song.pointer("/attributes/snippet/lines"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| {
                        v.as_str()
                            .or_else(|| v.get("text").and_then(Value::as_str))
                            .map(str::to_owned)
                    })
                    .collect()
            })
            .unwrap_or_default(),
    };
    LyricsSnippetPayload {
        song_id: song_id.to_owned(),
        song_name,
        artist_name,
        album_name,
        artwork_url,
        share_url,
        snippet_lines,
        start_ms,
        end_ms,
    }
}

pub async fn fetch_lyrics_snippet(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    song_id: &str,
    ts_ms: u64,
    te_ms: u64,
    tk: &str,
) -> Result<LyricsSnippetPayload, ApiError> {
    let q = AmpQuery::new(lang)
        .without_format_map()
        .without_language()
        .without_art_url()
        .param("l", lang)
        .param("ts", ts_ms.to_string())
        .param("te", te_ms.to_string())
        .param("tk", tk)
        .param("platform", "web")
        .param("omit[resource]", "autos")
        .add_to_set("with", &["album"]);

    let body = client
        .get_json(&format!("/v1/lyrics/{sf}/snippet/songs/{song_id}"), &q)
        .await?;
    Ok(parse_lyrics_snippet_response(&body, song_id, ts_ms, te_ms))
}

async fn fetch_grouping(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    name: &str,
) -> Result<Value, ApiError> {
    let tabs = if client.has_user_token().await {
        "subscriber"
    } else {
        "nonsubscriber"
    };
    let q = AmpQuery::new(lang)
        .param("name", name)
        .param("omit[resource:artists]", "autos")
        .param("relate[songs]", "albums")
        .param("include[albums]", "artists")
        .param("include[songs]", "artists")
        .param("include[music-videos]", "artists")
        .param("include[stations]", "events,radio-show")
        .param("include[editorial-elements]", "children,contents,room")
        .param("extend[station-events]", "editorialVideo")
        .param("fields[artists]", "name,url,artwork,editorialArtwork,genreNames,plainEditorialNotes")
        .param("fields[albums]", "artistName,artistUrl,artwork,contentRating,editorialArtwork,plainEditorialNotes,name,playParams,releaseDate,url,trackCount")
        .param("tabs", tabs)
        .set_art_url(&["c", "f"])
        .add_to_set("extend", &["editorialArtwork", "artistUrl", "plainEditorialNotes"]);

    client
        .get_edge_json(&format!("/v1/editorial/{sf}/groupings"), &q)
        .await
}

fn shelf_see_all_route(el: &Value) -> String {
    if let Some(room) = el.pointer("/relationships/room/data/0") {
        let rid = room.get("id").and_then(Value::as_str).unwrap_or("").trim();
        let rtype = room
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("rooms")
            .trim();
        if !rid.is_empty() {
            return match rtype {
                "multirooms" | "multiroom" => format!("/multi-room/{rid}"),
                "groupings" | "grouping" => format!("/grouping/{rid}"),
                "curators" | "apple-curators" => format!("/curator/{rid}"),
                _ => format!("/room/{rid}"),
            };
        }
    }
    let candidates = [
        el.pointer("/attributes/link/url").and_then(Value::as_str),
        el.pointer("/attributes/links/0/url")
            .and_then(Value::as_str),
        el.pointer("/attributes/url").and_then(Value::as_str),
    ];
    for raw in candidates.into_iter().flatten() {
        let trimmed = raw.trim();
        let path = trimmed
            .strip_prefix("https://music.apple.com")
            .or_else(|| trimmed.strip_prefix("https://beta.music.apple.com"))
            .unwrap_or(if trimmed.starts_with('/') {
                trimmed
            } else {
                ""
            });
        if !path.is_empty() && path.starts_with('/') {
            return path.to_owned();
        }
    }
    String::new()
}

fn parse_grouping_shelves(body: &Value) -> Vec<ShelfSection> {
    let mapper = ResourceMapper::from_response(body);
    let mut shelves = Vec::new();

    let def_tab = mapper
        .resource("default", "editorial-elements")
        .or_else(|| {
            let grouping = mapper.resources_for_type("groupings").into_iter().next()?;
            let tabs = mapper.related(grouping, "tabs");
            tabs.iter()
                .copied()
                .find(|t| attr_str(t, "name") == "Subscriber")
                .or_else(|| tabs.first().copied())
        });
    let Some(def_tab) = def_tab else {
        return shelves;
    };

    for shelf_el in mapper.related(def_tab, "children") {
        let shelf_id = shelf_el
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let kind_code = shelf_el
            .pointer("/attributes/editorialElementKind")
            .and_then(Value::as_str)
            .unwrap_or("");
        let shelf_title = attr_str(shelf_el, "name");
        let see_all_route = shelf_see_all_route(shelf_el);

        match kind_code {
            // 316: Editorial Hero / SuperHero Carousel
            "316" => {
                let mut items = Vec::new();
                for child_el in mapper.related(shelf_el, "children") {
                    let eyebrow = attr_str(child_el, "designBadge");
                    let target = mapper
                        .related(child_el, "contents")
                        .into_iter()
                        .next()
                        .unwrap_or(child_el);
                    let mut lockup = lockup_from_value(target);
                    if !eyebrow.is_empty() {
                        lockup.eyebrow = eyebrow;
                    }
                    let mut is_22_9 = false;
                    if lockup.hero_artwork_url.is_empty() {
                        if let Some((art_url, wide_22_9)) =
                            hero_card_artwork_from_value(target, 960, 540)
                        {
                            lockup.hero_artwork_url = art_url;
                            is_22_9 = wide_22_9;
                        } else {
                            lockup.hero_artwork_url = lockup.artwork_url.clone();
                        }
                    }
                    if lockup.video_url.is_empty() {
                        let v_keys: &[&str] = if is_22_9 {
                            &["motionWideVideo21x9", "motionMediumVideo16x9"]
                        } else {
                            &["motionMediumVideo16x9"]
                        };
                        let (v_url, p_art) = editorial_video_with_preview(target, v_keys, 960, 540);
                        let (v_url, p_art) = if v_url.is_empty() {
                            editorial_video_with_preview(child_el, v_keys, 960, 540)
                        } else {
                            (v_url, p_art)
                        };
                        lockup.video_url = v_url;
                        lockup.video_url_mobile = editorial_video_from_value(
                            target,
                            &["motionTallVideo3x4", "motionMediumVideo16x9"],
                        )
                        .or_else(|| {
                            editorial_video_from_value(
                                child_el,
                                &["motionTallVideo3x4", "motionMediumVideo16x9"],
                            )
                        })
                        .unwrap_or_default();
                        if lockup.hero_artwork_url.is_empty() && !p_art.is_empty() {
                            lockup.hero_artwork_url = p_art;
                        }
                    }
                    lockup.aspect_ratio = if is_22_9 {
                        "super_hero_wide".into()
                    } else {
                        "wide".into()
                    };
                    items.push(lockup);
                }
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: shelf_title,
                        kind: "hero".into(),
                        items,
                        tracks: Vec::new(),
                        ..Default::default()
                    });
                }
            }
            // 385: Brick / Promo Carousel
            "385" => {
                let mut items = Vec::new();
                for child_el in mapper.related(shelf_el, "children") {
                    let eyebrow = attr_str(child_el, "designTag");
                    let target = mapper
                        .related(child_el, "contents")
                        .into_iter()
                        .next()
                        .unwrap_or(child_el);
                    let mut lockup = lockup_from_value(target);
                    if !eyebrow.is_empty() {
                        lockup.eyebrow = eyebrow;
                    }
                    let promo_art = artwork_from_value(child_el, 480);
                    if !promo_art.is_empty() {
                        lockup.hero_artwork_url = promo_art;
                    }
                    lockup.aspect_ratio = "wide".into();
                    items.push(lockup);
                }
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: shelf_title,
                        kind: "brick".into(),
                        items,
                        tracks: Vec::new(),
                        ..Default::default()
                    });
                }
            }
            // 327: 4-Row Multi-Column Song Grid (Best New Songs, Trending Songs)
            "327" => {
                let tracks: Vec<TrackItem> = mapper
                    .related(shelf_el, "contents")
                    .into_iter()
                    .enumerate()
                    .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
                    .collect();
                if !tracks.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: shelf_title,
                        kind: "song_grid".into(),
                        items: Vec::new(),
                        tracks,
                        hide_chevron: see_all_route.is_empty(),
                        see_all_route,
                        ..Default::default()
                    });
                }
            }
            // 326: Standard Lockup Carousel (Albums, Playlists, Stations, Videos)
            "326" => {
                let contents = mapper.related(shelf_el, "contents");
                let items: Vec<LockupItem> = contents
                    .into_iter()
                    .map(|v| {
                        let mut item = lockup_from_value(v);
                        if item.kind == "music-videos" || item.kind == "uploaded-videos" {
                            item.aspect_ratio = "wide".into();
                        }
                        item
                    })
                    .collect();
                if !items.is_empty() {
                    let is_two_row = matches!(
                        shelf_title.as_str(),
                        "New Radio Episodes"
                            | "Artists Take Over"
                            | "Latest Radio Episodes"
                            | "Listen to Interviews"
                            | "More To Hear"
                    );
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: shelf_title,
                        kind: if is_two_row {
                            "two_row_lockup".into()
                        } else {
                            "lockup".into()
                        },
                        items,
                        tracks: Vec::new(),
                        hide_chevron: see_all_route.is_empty(),
                        see_all_route,
                        ..Default::default()
                    });
                }
            }
            // 394 / 317: Editorial / On Air Now Station Row
            "394" | "317" => {
                let contents = mapper.related(shelf_el, "contents");
                let items: Vec<LockupItem> = contents.into_iter().map(lockup_from_value).collect();
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: if shelf_title.is_empty() && kind_code == "394" {
                            "On Air Now".into()
                        } else {
                            shelf_title
                        },
                        kind: "lockup".into(),
                        items,
                        tracks: Vec::new(),
                        hide_chevron: see_all_route.is_empty(),
                        see_all_route,
                        ..Default::default()
                    });
                }
            }
            // 391: More to Explore (3-column link pills)
            "391" => {
                let mut items = Vec::new();
                if let Some(links) = shelf_el
                    .pointer("/attributes/links")
                    .and_then(Value::as_array)
                {
                    for (idx, link) in links.iter().enumerate() {
                        let label = link
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned();
                        let url = link.get("url").and_then(Value::as_str).unwrap_or("");
                        let route_path = url
                            .strip_prefix("https://music.apple.com")
                            .unwrap_or("")
                            .to_owned();
                        if !label.is_empty() {
                            items.push(LockupItem {
                                id: format!("link-{idx}"),
                                kind: "link".into(),
                                title: label,
                                route_path,
                                ..Default::default()
                            });
                        }
                    }
                }
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: shelf_title,
                        kind: "link_list".into(),
                        items,
                        tracks: Vec::new(),
                        ..Default::default()
                    });
                }
            }
            // 488: Apple Music Radio live stations / broadcast showcase shelf
            "488" => {
                let mut items = Vec::new();
                for child_el in mapper.related(shelf_el, "children") {
                    let target = mapper
                        .related(child_el, "contents")
                        .into_iter()
                        .next()
                        .unwrap_or(child_el);
                    let mut lockup = lockup_from_value(target);
                    if lockup.title.is_empty() {
                        lockup.title = attr_str(child_el, "name");
                    }
                    if lockup.eyebrow.is_empty() {
                        lockup.eyebrow = attr_str(child_el, "designBadge");
                    }
                    if lockup.hero_artwork_url.is_empty() {
                        lockup.hero_artwork_url = editorial_artwork_from_value(target, 960, 540)
                            .or_else(|| editorial_artwork_from_value(child_el, 960, 540))
                            .unwrap_or_else(|| lockup.artwork_url.clone());
                    }
                    if lockup.artwork_url.is_empty() {
                        lockup.artwork_url = lockup.hero_artwork_url.clone();
                    }
                    if !lockup.title.is_empty() || !lockup.artwork_url.is_empty() {
                        items.push(lockup);
                    }
                }
                if items.is_empty() {
                    for res in mapper.related(shelf_el, "contents") {
                        let lockup = lockup_from_value(res);
                        if !lockup.title.is_empty() || !lockup.artwork_url.is_empty() {
                            items.push(lockup);
                        }
                    }
                }
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: if shelf_title.is_empty() {
                            "Live Radio".into()
                        } else {
                            shelf_title
                        },
                        kind: "lockup".into(),
                        items,
                        tracks: Vec::new(),
                        ..Default::default()
                    });
                }
            }
            other => {
                let mut items: Vec<LockupItem> = mapper
                    .related(shelf_el, "contents")
                    .into_iter()
                    .map(lockup_from_value)
                    .filter(|l| !l.title.is_empty() || !l.artwork_url.is_empty())
                    .collect();
                if items.is_empty() {
                    for child_el in mapper.related(shelf_el, "children") {
                        let target = mapper
                            .related(child_el, "contents")
                            .into_iter()
                            .next()
                            .unwrap_or(child_el);
                        let l = lockup_from_value(target);
                        if !l.title.is_empty() || !l.artwork_url.is_empty() {
                            items.push(l);
                        }
                    }
                }
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: shelf_id,
                        title: shelf_title,
                        kind: "lockup".into(),
                        items,
                        tracks: Vec::new(),
                        ..Default::default()
                    });
                } else if !other.is_empty() && !matches!(other, "322" | "332" | "382") {
                    eprintln!(
                        "[amuseic-api] unhandled editorialElementKind={other:?} name={shelf_title:?}"
                    );
                }
            }
        }
    }

    shelves
}

pub async fn fetch_search_landing(
    client: &AmpClient,
    sf: &str,
    lang: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("name", "search-landing")
        .param("omit[resource]", "autos")
        .set_art_url(&["c", "f"])
        .add_to_set("extend", &["editorialArtwork"])
        .add_to_set(
            "types",
            &["activities", "apple-curators", "editorial-items"],
        );

    let body = client
        .get_edge_json(&format!("/v1/recommendations/{sf}"), &q)
        .await?;

    let mapper = ResourceMapper::from_response(&body);
    let mut shelves = Vec::new();

    let build_category_lockup = |v: &Value| -> Option<LockupItem> {
        let mut l = lockup_from_value(v);
        if l.title.is_empty() {
            l.title = attr_str(v, "shortName");
        }
        if l.title.is_empty() {
            l.title = v
                .pointer("/attributes/editorialNotes/name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
        }
        if let Some(sub_hero) = v
            .pointer("/attributes/editorialArtwork/subscriptionHero/url")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            l.artwork_url = format_artwork_url(
                sub_hero,
                480,
                270,
                Some("sr"),
                None,
                ArtworkFormat::Jpeg,
                2.0,
            );
        } else if let Some(hero) = editorial_artwork_from_value(v, 480, 270) {
            l.artwork_url = hero;
        }
        let raw_url = attr_str(v, "url");
        if let Some(stripped) = raw_url.strip_prefix("https://music.apple.com") {
            let parts: Vec<&str> = stripped.trim_start_matches('/').split('/').collect();
            if parts.len() >= 2 && parts[0].len() == 2 {
                l.route_path = format!("/{}", parts[1..].join("/"));
            } else if !stripped.is_empty() {
                l.route_path = stripped.to_owned();
            }
        }
        if l.route_path.is_empty() && !l.id.is_empty() {
            l.route_path = match l.kind.as_str() {
                "apple-curators" | "curators" => format!("/curator/{}", l.id),
                "activities" => format!("/grouping/{}", l.id),
                "editorial-items" => format!("/room/{}", l.id),
                _ => format!(
                    "/search?term={}",
                    url::form_urlencoded::byte_serialize(
                        l.title.replace("Apple Music ", "").as_bytes()
                    )
                    .collect::<String>()
                ),
            };
        }
        l.aspect_ratio = "wide".into();
        if !l.artwork_url.is_empty() && !l.title.is_empty() {
            Some(l)
        } else {
            None
        }
    };

    let mut seen_ids = std::collections::HashSet::new();
    let mut merged_items = Vec::new();
    let mut merged_title: Option<String> = None;
    for rec in extract_data_identifiers(&body)
        .into_iter()
        .filter_map(|ident| mapper.resource(&ident.id, &ident.resource_type))
    {
        if merged_title.is_none() {
            if let Some(t) = rec
                .pointer("/attributes/title/stringForDisplay")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                merged_title = Some(t.to_owned());
            }
        }
        for res in mapper.related(rec, "contents") {
            if let Some(l) = build_category_lockup(res) {
                if seen_ids.insert(l.id.clone()) {
                    merged_items.push(l);
                }
            }
        }
    }
    if !merged_items.is_empty() {
        shelves.push(ShelfSection {
            id: "search-landing-categories".into(),
            title: merged_title.unwrap_or_else(|| "Browse Categories".into()),
            kind: "category_grid".into(),
            items: merged_items,
            tracks: Vec::new(),
            ..Default::default()
        });
    }

    if shelves.is_empty() {
        let mut items = Vec::new();
        for rtype in ["activities", "apple-curators", "editorial-items"] {
            for v in mapper.resources_for_type(rtype) {
                if let Some(l) = build_category_lockup(v) {
                    if seen_ids.insert(l.id.clone()) {
                        items.push(l);
                    }
                }
            }
        }
        if !items.is_empty() {
            shelves.push(ShelfSection {
                id: "search-landing-categories".into(),
                title: "Browse Categories".into(),
                kind: "category_grid".into(),
                items,
                tracks: Vec::new(),
                ..Default::default()
            });
        }
    }

    Ok(PageData {
        title: "Search".into(),
        shelves,
        ..Default::default()
    })
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SearchSuggestionItem {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub artwork_url: String,
    pub route: String,
    pub search_term: String,
}

pub async fn fetch_search_suggestion_items(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    term: &str,
) -> Result<Vec<SearchSuggestionItem>, ApiError> {
    let q = AmpQuery::new(lang)
        .param("term", term)
        .param("kinds", "terms,topResults")
        .param(
            "fields[albums]",
            "artistName,artwork,contentRating,name,playParams,url",
        )
        .param("fields[artists]", "url,name,artwork")
        .add_to_set("with", &["naturalLanguage"])
        .add_to_set(
            "types",
            &[
                "activities",
                "albums",
                "artists",
                "editorial-items",
                "music-movies",
                "music-videos",
                "playlists",
                "record-labels",
                "songs",
                "stations",
                "tv-episodes",
            ],
        )
        .param("limit[results:terms]", "5")
        .param("limit[results:topResults]", "10")
        .param("omit[resource]", "autos")
        .set_art_url(&["c", "f"]);

    let body = client
        .get_edge_json(&format!("/v1/catalog/{sf}/search/suggestions"), &q)
        .await?;

    Ok(parse_search_suggestion_items(&body))
}

pub fn parse_search_suggestion_items(body: &Value) -> Vec<SearchSuggestionItem> {
    let mapper = ResourceMapper::from_response(body);
    let mut items = Vec::new();
    let mut seen_terms = std::collections::HashSet::new();
    let mut seen_ids = std::collections::HashSet::new();

    if let Some(arr) = body
        .pointer("/results/suggestions")
        .and_then(Value::as_array)
    {
        for s in arr {
            let kind = s.get("kind").and_then(Value::as_str).unwrap_or("");
            if kind == "topResults" || s.get("content").is_some() {
                if let Some(content) = s.get("content") {
                    let res = resolve_or_inline(&mapper, content);
                    let id = res
                        .get("id")
                        .and_then(Value::as_str)
                        .or_else(|| content.get("id").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_owned();
                    let rtype = res
                        .get("type")
                        .and_then(Value::as_str)
                        .or_else(|| content.get("type").and_then(Value::as_str))
                        .unwrap_or("")
                        .to_owned();
                    let title = attr_str(res, "name");
                    if id.is_empty() || title.is_empty() {
                        continue;
                    }
                    if !seen_ids.insert((rtype.clone(), id.clone())) {
                        continue;
                    }
                    let artist = attr_str(res, "artistName");
                    let curator = attr_str(res, "curatorName");
                    let type_label = match rtype.as_str() {
                        "songs" => "Song",
                        "albums" => "Album",
                        "artists" => "Artist",
                        "playlists" => "Playlist",
                        "music-videos" => "Music Video",
                        "stations" => "Station",
                        _ => "",
                    };
                    let subtitle = if !artist.is_empty() && !type_label.is_empty() {
                        format!("{type_label} \u{00B7} {artist}")
                    } else if !curator.is_empty() && !type_label.is_empty() {
                        format!("{type_label} \u{00B7} {curator}")
                    } else if !artist.is_empty() {
                        artist
                    } else {
                        type_label.to_owned()
                    };
                    let route = match rtype.as_str() {
                        "albums" => format!("/album/{id}"),
                        "artists" => format!("/artist/{id}"),
                        "playlists" => format!("/playlist/{id}"),
                        "songs" => format!("/song/{id}"),
                        "music-videos" => format!("/music-video/{id}"),
                        "stations" => format!("/radio/{id}"),
                        "curators" | "apple-curators" => format!("/curator/{id}"),
                        _ => format!("/search?term={title}"),
                    };
                    let artwork_url = artwork_from_value(res, 80);
                    items.push(SearchSuggestionItem {
                        kind: rtype,
                        id,
                        title: title.clone(),
                        subtitle,
                        artwork_url,
                        route,
                        search_term: title,
                    });
                }
            } else {
                let disp = s
                    .get("displayTerm")
                    .or_else(|| s.get("searchTerm"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                let sterm = s
                    .get("searchTerm")
                    .or_else(|| s.get("displayTerm"))
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_owned();
                if !disp.is_empty() && seen_terms.insert(disp.to_lowercase()) {
                    items.push(SearchSuggestionItem {
                        kind: "term".into(),
                        id: String::new(),
                        title: disp,
                        subtitle: String::new(),
                        artwork_url: String::new(),
                        route: String::new(),
                        search_term: sterm,
                    });
                }
            }
        }
    }
    items
}

pub async fn fetch_track_relations(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    track_id: &str,
    track_kind: &str,
) -> (String, String) {
    let tid_trim = track_id.trim();
    if tid_trim.is_empty()
        || tid_trim.starts_with("ra.")
        || tid_trim.starts_with("st.")
        || track_kind == "stations"
        || track_kind == "radio-stations"
    {
        return (String::new(), String::new());
    }
    let is_lib = track_id.starts_with("i.") || track_kind.starts_with("library-");
    let (path, q) = if is_lib {
        (
            format!("/v1/me/library/songs/{track_id}"),
            AmpQuery::new(lang).param("include", "catalog,artists,albums"),
        )
    } else {
        (
            format!("/v1/catalog/{sf}/songs/{track_id}"),
            AmpQuery::new(lang).param("include", "artists,albums"),
        )
    };
    let Ok(body) = client.get_json(&path, &q).await else {
        return (String::new(), String::new());
    };
    let mapper = ResourceMapper::from_response(&body);
    let song = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"));
    let Some(song) = song else {
        return (String::new(), String::new());
    };

    let mut artist_id = song
        .pointer("/relationships/artists/data/0/id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let mut album_id = song
        .pointer("/relationships/albums/data/0/id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    if let Some(cat_id) = song
        .pointer("/relationships/catalog/data/0/id")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        if artist_id.is_empty() || album_id.is_empty() || artist_id.starts_with("r.") || album_id.starts_with("l.") {
            let cq = AmpQuery::new(lang).param("include", "artists,albums");
            if let Ok(cbody) = client
                .get_json(&format!("/v1/catalog/{sf}/songs/{cat_id}"), &cq)
                .await
            {
                let cmapper = ResourceMapper::from_response(&cbody);
                let csong = extract_data_identifiers(&cbody)
                    .first()
                    .and_then(|d| cmapper.resource(&d.id, &d.resource_type))
                    .or_else(|| cbody.pointer("/data/0"));
                if let Some(cs) = csong {
                    if let Some(aid) = cs
                        .pointer("/relationships/artists/data/0/id")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    {
                        artist_id = aid.to_owned();
                    }
                    if let Some(albid) = cs
                        .pointer("/relationships/albums/data/0/id")
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    {
                        album_id = albid.to_owned();
                    }
                }
            }
        }
    }

    (artist_id, album_id)
}

pub async fn resolve_artist_id_by_name(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    artist_name: &str,
) -> Option<String> {
    let needle = artist_name.trim();
    if needle.is_empty() {
        return None;
    }
    let q = AmpQuery::new(lang)
        .param("term", needle)
        .param("types", "artists")
        .param("limit", "5")
        .param("fields[artists]", "name");
    let body = client
        .get_json(&format!("/v1/catalog/{sf}/search"), &q)
        .await
        .ok()?;
    let artists = body.pointer("/results/artists/data")?.as_array()?;
    let needle_lower = needle.to_ascii_lowercase();
    for item in artists {
        let name = item
            .pointer("/attributes/name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if name.to_ascii_lowercase() == needle_lower {
            if let Some(id) = item.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                return Some(id.to_owned());
            }
        }
    }
    artists
        .first()
        .and_then(|item| item.get("id").and_then(Value::as_str))
        .filter(|s| !s.is_empty())
        .map(ToOwned::to_owned)
}

pub async fn fetch_search_suggestions(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    term: &str,
) -> Result<Vec<String>, ApiError> {
    let q = AmpQuery::new(lang)
        .param("term", term)
        .param("kinds", "terms,topResults")
        .param(
            "fields[albums]",
            "artistName,artwork,contentRating,name,playParams,url",
        )
        .param("fields[artists]", "url,name,artwork")
        .add_to_set("with", &["naturalLanguage"])
        .add_to_set(
            "types",
            &[
                "activities",
                "albums",
                "artists",
                "editorial-items",
                "music-movies",
                "music-videos",
                "playlists",
                "record-labels",
                "songs",
                "stations",
                "tv-episodes",
            ],
        )
        .param("limit[results:terms]", "5")
        .param("limit[results:topResults]", "10")
        .param("omit[resource]", "autos")
        .set_art_url(&["c", "f"]);

    let body = client
        .get_edge_json(&format!("/v1/catalog/{sf}/search/suggestions"), &q)
        .await?;

    Ok(parse_search_suggestions_response(&body))
}

fn parse_search_suggestions_response(body: &Value) -> Vec<String> {
    let mapper = ResourceMapper::from_response(body);
    let mut suggestions = Vec::new();
    let mut seen = std::collections::HashSet::new();
    if let Some(arr) = body
        .pointer("/results/suggestions")
        .and_then(Value::as_array)
    {
        for s in arr {
            let resolved_top = s
                .get("content")
                .map(|c| resolve_or_inline(&mapper, c))
                .and_then(|res| res.pointer("/attributes/name").and_then(Value::as_str))
                .map(str::to_owned);
            let candidate = s
                .get("displayTerm")
                .or_else(|| s.get("searchTerm"))
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or(resolved_top);
            if let Some(disp) = candidate
                .map(|c| c.trim().to_owned())
                .filter(|c| !c.is_empty())
            {
                if seen.insert(disp.to_lowercase()) {
                    suggestions.push(disp);
                }
            }
        }
    }
    suggestions
}

pub async fn fetch_search_results(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    term: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("term", term)
        .param("limit", "21")
        .add_to_set(
            "types",
            &[
                "activities",
                "albums",
                "apple-curators",
                "artists",
                "curators",
                "editorial-items",
                "music-movies",
                "music-videos",
                "playlists",
                "record-labels",
                "songs",
                "stations",
                "tv-episodes",
                "uploaded-videos",
            ],
        )
        .add_to_set("extend", &["artistUrl"])
        .add_to_set(
            "with",
            &[
                "serverBubbles",
                "lyrics",
                "lyricHighlights",
                "subtitles",
                "naturalLanguage",
            ],
        )
        .param("art[music-videos:url]", "c")
        .param("relate[albums]", "artists")
        .param("relate[songs]", "albums")
        .param("include[albums]", "artists")
        .param("include[songs]", "artists")
        .param("include[music-videos]", "artists")
        .param("include[stations]", "radio-show")
        .param("fields[artists]", "url,name,artwork")
        .param("fields[albums]", "artistName,artistUrl,artwork,contentRating,editorialArtwork,editorialNotes,name,playParams,releaseDate,url,trackCount")
        .param("omit[resource]", "autos");

    let mut body = client
        .get_edge_json(&format!("/v1/catalog/{sf}/search"), &q)
        .await?;

    if client.has_user_token().await {
        if let Ok(social_body) =
            crate::extended_endpoints::fetch_social_search(client, sf, lang, term).await
        {
            if let (Some(dst_res), Some(src_res)) = (
                body.get_mut("resources").and_then(Value::as_object_mut),
                social_body.get("resources").and_then(Value::as_object),
            ) {
                for (rtype, map) in src_res {
                    if let Some(src_map) = map.as_object() {
                        let entry = dst_res
                            .entry(rtype.clone())
                            .or_insert_with(|| Value::Object(serde_json::Map::new()));
                        if let Some(dst_map) = entry.as_object_mut() {
                            for (k, v) in src_map {
                                dst_map.insert(k.clone(), v.clone());
                            }
                        }
                    }
                }
            }
            if let (Some(dst_results), Some(src_results)) = (
                body.get_mut("results").and_then(Value::as_object_mut),
                social_body.get("results").and_then(Value::as_object),
            ) {
                for key in ["playlist", "profile", "top"] {
                    if let Some(src_group) = src_results.get(key) {
                        if let Some(dst_group) = dst_results.get_mut(key) {
                            if let (Some(dst_arr), Some(src_arr)) = (
                                dst_group.get_mut("data").and_then(Value::as_array_mut),
                                src_group.get("data").and_then(Value::as_array),
                            ) {
                                dst_arr.extend(src_arr.iter().cloned());
                            }
                        } else {
                            dst_results.insert(key.to_owned(), src_group.clone());
                        }
                    }
                }
            }
        }
    }

    Ok(parse_search_results_page(&body, term))
}

fn parse_search_results_page(body: &Value, term: &str) -> PageData {
    let mapper = ResourceMapper::from_response(body);
    let mut shelves = Vec::new();
    let mut subtitle = String::new();

    if let Some(qc_text) = body
        .pointer("/results/queryContext/text")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        subtitle = qc_text.to_owned();
    }

    let Some(results) = body.get("results").and_then(Value::as_object) else {
        return PageData {
            title: format!("Results for \u{201c}{term}\u{201d}"),
            subtitle,
            shelves,
            ..Default::default()
        };
    };

    let mut order: Vec<String> = body
        .pointer("/meta/results/order")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default();
    for fallback in [
        "top",
        "artist",
        "song",
        "album",
        "playlist",
        "profile",
        "curator",
        "category",
        "radio_show",
        "radio_episode",
        "record_label",
        "station",
        "music_video",
        "video_extra",
    ] {
        if !order.iter().any(|k| k == fallback) {
            order.push(fallback.to_owned());
        }
    }

    for group_key in order {
        let plural = match group_key.as_str() {
            "song" => "songs",
            "artist" => "artists",
            "album" => "albums",
            "playlist" => "playlists",
            "profile" => "social-profiles",
            "curator" => "curators",
            "category" => "activities",
            "radio_show" => "apple-curators",
            "radio_episode" => "radio-episodes",
            "record_label" => "record-labels",
            "station" => "stations",
            "music_video" => "music-videos",
            "video_extra" => "uploaded-videos",
            other => other,
        };
        let Some(sec) = results.get(&group_key).or_else(|| results.get(plural)) else {
            continue;
        };
        let Some(data) = sec.get("data").and_then(Value::as_array) else {
            continue;
        };
        if data.is_empty() {
            continue;
        }
        let fallback_title = match group_key.as_str() {
            "top" => "Top Results",
            "song" => "Songs",
            "artist" => "Artists",
            "album" => "Albums",
            "playlist" => "Playlists",
            "profile" => "Profiles",
            "curator" => "Curators",
            "category" => "Categories",
            "radio_show" => "Radio Shows",
            "radio_episode" => "Radio Episodes",
            "record_label" => "Record Labels",
            "station" => "Stations",
            "music_video" => "Music Videos",
            "video_extra" => "Video Extras",
            _ => "Results",
        };
        let title = sec
            .get("name")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .unwrap_or(fallback_title)
            .to_owned();

        let norm_group_key = match group_key.as_str() {
            "song" => "songs",
            "album" => "albums",
            "artist" => "artists",
            "playlist" => "playlists",
            other => other,
        };

        if group_key == "song" || group_key == "songs" {
            let song_tracks: Vec<TrackItem> = data
                .iter()
                .enumerate()
                .map(|(idx, item)| {
                    track_with_catalog_fallback(&mapper, resolve_or_inline(&mapper, item), (idx + 1) as u32)
                })
                .collect();
            if !song_tracks.is_empty() {
                shelves.push(ShelfSection {
                    id: format!("search-{norm_group_key}"),
                    title,
                    kind: "song_grid".into(),
                    items: Vec::new(),
                    tracks: song_tracks,
                    ..Default::default()
                });
            }
            continue;
        }

        let is_wide = group_key == "music_video" || group_key == "video_extra";
        let items: Vec<LockupItem> = data
            .iter()
            .map(|item| {
                let mut l = lockup_from_value(resolve_or_inline(&mapper, item));
                if is_wide {
                    l.aspect_ratio = "wide".into();
                }
                l
            })
            .filter(|l| !l.title.is_empty())
            .collect();
        if !items.is_empty() {
            shelves.push(ShelfSection {
                id: format!("search-{norm_group_key}"),
                title,
                kind: if group_key == "top" {
                    "top_search_lockup".into()
                } else {
                    "lockup".into()
                },
                items,
                tracks: Vec::new(),
                ..Default::default()
            });
        }
    }

    if shelves.is_empty() && subtitle.is_empty() {
        if let Some(reason) = body
            .pointer("/meta/results/reason/text")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            subtitle = reason.to_owned();
        }
    }

    PageData {
        title: format!("Results for \u{201c}{term}\u{201d}"),
        subtitle,
        shelves,
        ..Default::default()
    }
}

pub async fn fetch_album(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "record-labels,artists,tracks")
        .param("meta[albums:tracks]", "popularity")
        .param("include[songs]", "artists,composers,albums")
        .param("include[playlists]", "curator")
        .param("include[music-videos]", "artists")
        .param("fields[artists]", "name,url")
        .param("fields[record-labels]", "name,url")
        .param("fields[curators]", "name")
        .add_to_set(
            "views",
            &[
                "appears-on",
                "more-by-artist",
                "related-videos",
                "other-versions",
                "you-might-also-like",
                "audio-extras",
                "video-extras",
            ],
        )
        .add_to_set(
            "extend",
            &[
                "offers",
                "editorialArtwork",
                "editorialVideo",
                "extendedAssetUrls",
                "seoTitle",
                "seoDescription",
            ],
        );

    let body = client
        .get_json(&format!("/v1/catalog/{sf}/albums/{id}"), &q)
        .await?;

    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let album = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/catalog/{sf}/albums/{id}")))?;

    let album_artist_id = album
        .pointer("/relationships/artists/data/0/id")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            mapper
                .related(album, "artists")
                .first()
                .and_then(|a| a.get("id").and_then(Value::as_str))
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default();

    let tracks: Vec<TrackItem> = mapper
        .related(album, "tracks")
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let mut t = track_with_catalog_fallback(&mapper, v, (i + 1) as u32);
            if t.album_id.is_empty() {
                t.album_id = id.to_owned();
            }
            if t.artist_id.is_empty() && !album_artist_id.is_empty() {
                t.artist_id = album_artist_id.clone();
            }
            t
        })
        .collect();

    let mut shelves = Vec::new();
    for (view_key, title) in [
        ("appears-on", "Featured On"),
        ("more-by-artist", "More By Artist"),
        ("related-videos", "Music Videos"),
        ("you-might-also-like", "You Might Also Like"),
        ("other-versions", "Other Versions"),
        ("audio-extras", "Audio Extras"),
        ("video-extras", "Video Extras"),
    ] {
        let items = view_lockups(&mapper, album, view_key);
        if !items.is_empty() {
            shelves.push(ShelfSection {
                id: format!("album-{view_key}"),
                title: title.into(),
                kind: "lockup".into(),
                items,
                tracks: Vec::new(),
                ..Default::default()
            });
        }
    }

    let (bg_color, is_dark_ambient) = bg_color_and_dark(album);

    let video_url = editorial_video_from_value(album, &["motionDetailSquare"]).unwrap_or_default();
    let video_url_mobile =
        editorial_video_from_value(album, &["motionDetailTall", "motionDetailSquare"])
            .unwrap_or_default();

    let mut page = PageData {
        title: attr_str(album, "name"),
        subtitle: attr_str(album, "artistName"),
        artist_id: album_artist_id,
        artwork_url: detail_static_artwork(album, 600),
        video_url,
        video_url_mobile,
        bg_color,
        is_dark_ambient,
        editorial_notes: album
            .pointer("/attributes/editorialNotes/standard")
            .or_else(|| album.pointer("/attributes/editorialNotes/short"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        genre: album
            .pointer("/attributes/genreNames/0")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        release_date: attr_str(album, "releaseDate"),
        copyright: attr_str(album, "copyright"),
        resource_id: id.to_owned(),
        resource_kind: "albums".into(),
        share_url: attr_str(album, "url"),
        shelves,
        tracks,
        ..Default::default()
    };
    hydrate_catalog_detail_user_states(client, sf, lang, "albums", id, &mut page).await;
    Ok(page)
}

pub async fn fetch_playlist(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "curator,tracks")
        .param("include[songs]", "artists")
        .param("omit[resource]", "autos")
        .param("limit[collaborators]", "100")
        .param(
            "fields[collaborators]",
            "name,handle,artwork,socialProfileUrl,role",
        )
        .param("associate[playlists:tracks]", "collaborators,reactions")
        .add_to_set("with", &["lightProfiles"])
        .add_to_set("views", &["more-by-curator", "featured-artists"])
        .param("limit[view.more-by-curator]", "15")
        .param("limit[view.featured-artists]", "15")
        .add_to_set(
            "extend",
            &[
                "editorialArtwork",
                "editorialVideo",
                "extendedAssetUrls",
                "followState",
            ],
        )
        .param("relate[playlists]", "tracks");

    let body = client
        .get_json(&format!("/v1/catalog/{sf}/playlists/{id}"), &q)
        .await?;

    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let playlist = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/catalog/{sf}/playlists/{id}")))?;

    let mut tracks: Vec<TrackItem> = mapper
        .related(playlist, "tracks")
        .into_iter()
        .enumerate()
        .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
        .collect();

    let mut next_tracks_href = playlist
        .pointer("/relationships/tracks/next")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned);
    for _ in 0..30 {
        let Some(href) = next_tracks_href.take() else {
            break;
        };
        let Ok(next_body) = crate::extended_endpoints::fetch_next_cursor(
            client,
            crate::client::AmpHost::Default,
            &href,
            lang,
        )
        .await
        else {
            break;
        };
        let next_mapper = ResourceMapper::from_response(&next_body);
        if let Some(arr) = next_body.get("data").and_then(Value::as_array) {
            for item in arr {
                let resolved = resolve_or_inline(&next_mapper, item);
                let num = (tracks.len() + 1) as u32;
                tracks.push(track_with_catalog_fallback(&next_mapper, resolved, num));
            }
        }
        next_tracks_href = next_body
            .get("next")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .map(str::to_owned);
    }

    let mut shelves = Vec::new();
    let featured_artists = view_lockups(&mapper, playlist, "featured-artists");
    if !featured_artists.is_empty() {
        shelves.push(ShelfSection {
            id: "playlist-featured-artists".into(),
            title: "Featured Artists".into(),
            kind: "lockup".into(),
            items: featured_artists,
            tracks: Vec::new(),
            ..Default::default()
        });
    }
    let more_by_curator = view_lockups(&mapper, playlist, "more-by-curator");
    if !more_by_curator.is_empty() {
        let curator_name = attr_str(playlist, "curatorName");
        let title = if curator_name.is_empty() {
            "More by Curator".into()
        } else {
            format!("More by {curator_name}")
        };
        shelves.push(ShelfSection {
            id: "playlist-more-by-curator".into(),
            title,
            kind: "lockup".into(),
            items: more_by_curator,
            tracks: Vec::new(),
            ..Default::default()
        });
    }

    let (bg_color, is_dark_ambient) = bg_color_and_dark(playlist);

    let video_url =
        editorial_video_from_value(playlist, &["motionDetailSquare"]).unwrap_or_default();
    let video_url_mobile =
        editorial_video_from_value(playlist, &["motionDetailTall", "motionDetailSquare"])
            .unwrap_or_default();

    let mut page = PageData {
        title: attr_str(playlist, "name"),
        subtitle: attr_str(playlist, "curatorName"),
        artwork_url: detail_static_artwork(playlist, 600),
        video_url,
        video_url_mobile,
        bg_color,
        is_dark_ambient,
        editorial_notes: playlist
            .pointer("/attributes/description/standard")
            .or_else(|| playlist.pointer("/attributes/description/short"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        release_date: attr_str(playlist, "lastModifiedDate"),
        resource_id: id.to_owned(),
        resource_kind: "playlists".into(),
        share_url: attr_str(playlist, "url"),
        shelves,
        tracks,
        ..Default::default()
    };
    hydrate_catalog_detail_user_states(client, sf, lang, "playlists", id, &mut page).await;
    Ok(page)
}

pub async fn fetch_artist(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "albums,songs,playlists,music-videos")
        .param("include[songs]", "artists")
        .param(
            "views",
            &[
                "featured-release",
                "latest-release",
                "top-songs",
                "full-albums",
                "singles",
                "live-albums",
                "playlists",
                "music-videos",
                "similar-artists",
                "all-upcoming-concerts",
            ]
            .join(","),
        )
        .param("include[concerts]", "venues")
        .add_to_set(
            "extend",
            &[
                "editorialArtwork",
                "editorialVideo",
                "hero",
                "artistBio",
                "keyColor",
            ],
        )
        .param("omit[resource]", "autos");

    let body = client
        .get_json(&format!("/v1/catalog/{sf}/artists/{id}"), &q)
        .await?;

    let mut page = parse_artist_response(&body, id)?;
    hydrate_catalog_detail_user_states(client, sf, lang, "artists", id, &mut page).await;
    Ok(page)
}

fn parse_artist_response(body: &Value, id: &str) -> Result<PageData, ApiError> {
    let mapper = ResourceMapper::from_response(body);
    let ids = extract_data_identifiers(body);
    let artist = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/catalog/artists/{id}")))?;

    let mut shelves = Vec::new();

    let artist_name = attr_str(artist, "name");
    let map_release_items = |vals: Vec<&Value>| -> Vec<LockupItem> {
        vals.into_iter()
            .map(|v| {
                let mut item = lockup_from_value(v);
                let rel_date = attr_str(v, "releaseDate");
                let track_count = v
                    .pointer("/attributes/trackCount")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
                if !rel_date.is_empty() {
                    item.eyebrow = rel_date;
                }
                if track_count > 0 {
                    item.description = if track_count == 1 {
                        "1 song".into()
                    } else {
                        format!("{track_count} songs")
                    };
                }
                item
            })
            .collect()
    };

    let latest_vals = view_values(&mapper, artist, "latest-release");
    let featured_vals = view_values(&mapper, artist, "featured-release");
    let (latest_title, latest_items) = if !featured_vals.is_empty() {
        let ttl = artist
            .pointer("/views/featured-release/attributes/title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty() && *s != "Featured Release")
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| format!("Pinned by {artist_name}"));
        (ttl, map_release_items(featured_vals))
    } else {
        ("Latest Release".to_owned(), map_release_items(latest_vals))
    };
    if !latest_items.is_empty() {
        shelves.push(ShelfSection {
            id: "artist-latest-release".into(),
            title: latest_title,
            kind: "latest_release".into(),
            items: latest_items,
            tracks: Vec::new(),
            ..Default::default()
        });
    }

    let songs: Vec<TrackItem> = view_values(&mapper, artist, "top-songs")
        .into_iter()
        .take(12)
        .enumerate()
        .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
        .collect();
    if !songs.is_empty() {
        shelves.push(ShelfSection {
            id: "artist-top-songs".into(),
            title: "Top Songs".into(),
            kind: "song_grid".into(),
            items: Vec::new(),
            tracks: songs,
            see_all_route: format!("/artist/{id}/see-all/top-songs"),
            ..Default::default()
        });
    }

    for (view_key, title, wide) in [
        ("full-albums", "Albums", false),
        ("singles", "Singles & EPs", false),
        ("live-albums", "Live Albums", false),
        ("compilation-albums", "Compilations", false),
        ("appears-on-albums", "Appears On", false),
        ("music-videos", "Music Videos", true),
        ("playlists", "Artist Playlists", false),
        ("similar-artists", "Similar Artists", false),
    ] {
        let mut items = view_lockups(&mapper, artist, view_key);
        if wide {
            for it in &mut items {
                it.aspect_ratio = "wide".into();
            }
        }
        if !items.is_empty() {
            shelves.push(ShelfSection {
                id: format!("artist-{view_key}"),
                title: title.into(),
                kind: "lockup".into(),
                items,
                tracks: Vec::new(),
                see_all_route: format!("/artist/{id}/see-all/{view_key}"),
                ..Default::default()
            });
        }
        if view_key == "music-videos" {
            let upcoming_concerts: Vec<LockupItem> =
                concert_view_resources(&mapper, artist, "all-upcoming-concerts")
                    .into_iter()
                    .map(|c| concert_lockup_from_value(c, &mapper))
                    .filter(|l| !l.title.is_empty())
                    .take(8)
                    .collect();
            if !upcoming_concerts.is_empty() {
                shelves.push(ShelfSection {
                    id: "artist-upcoming-concerts".into(),
                    title: "All Upcoming Concerts".into(),
                    kind: "concert_list".into(),
                    see_all_route: format!("/concerts/artist/{id}"),
                    items: upcoming_concerts,
                    ..Default::default()
                });
            }
        }
    }

    let centered_fullscreen_art = artist
        .pointer("/attributes/editorialArtwork/centeredFullscreenBackground/url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|raw| {
            format_artwork_url_js(
                raw,
                2400,
                933,
                Some("sr"),
                Some(60),
                ArtworkFormat::Webp,
                1.0,
            )
        });

    let identity_hero_art = artist
        .pointer("/attributes/hero/0/content/0/artwork")
        .and_then(|art| {
            let raw = art
                .get("url")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?;
            let has_vf = art
                .get("recommendedCropCodes")
                .and_then(Value::as_array)
                .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some("vf")));
            if !has_vf {
                return None;
            }
            Some(format_artwork_url_js(
                raw,
                2400,
                933,
                Some("vf"),
                Some(60),
                ArtworkFormat::Webp,
                1.0,
            ))
        });

    let wide_video_preview_art = [
        ("motionArtistFullscreen16x9", "sr"),
        ("motionArtistWide16x9", "sr"),
        ("motionArtistSingular16x9", "cc"),
    ]
    .into_iter()
    .find_map(|(key, crop)| {
        artist
            .pointer(&format!("/attributes/editorialVideo/{key}/previewFrame/url"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(|raw| {
                format_artwork_url_js(
                    raw,
                    2400,
                    933,
                    Some(crop),
                    Some(60),
                    ArtworkFormat::Webp,
                    1.0,
                )
            })
    });

    let hero_artwork_url = centered_fullscreen_art
        .or(identity_hero_art)
        .or(wide_video_preview_art)
        .unwrap_or_default();

    let artist_portrait_url = artist
        .pointer("/attributes/editorialArtwork/vipSquare/url")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(|raw| format_artwork_url(raw, 380, 380, Some("sr"), None, ArtworkFormat::Webp, 2.0))
        .or_else(|| {
            artist
                .pointer("/attributes/hero/0/content/0/artwork/url")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(|raw| {
                    format_artwork_url(raw, 380, 380, Some("sr"), None, ArtworkFormat::Webp, 2.0)
                })
        })
        .or_else(|| {
            artist
                .pointer("/attributes/artwork/url")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(|raw| {
                    format_artwork_url(raw, 380, 380, Some("ac"), None, ArtworkFormat::Webp, 2.0)
                })
        })
        .unwrap_or_default();

    let key_color = artist
        .pointer("/attributes/keyColor")
        .and_then(Value::as_str)
        .map(|s| s.trim_start_matches('#'))
        .filter(|s| s.len() == 6 && s.chars().all(|c| c.is_ascii_hexdigit()))
        .map(|s| format!("#{s}"))
        .unwrap_or_default();

    let logo_artwork_url = artist
        .pointer("/attributes/editorialArtwork/musicContentColorLogoTrimmed")
        .and_then(|logo| {
            let raw = logo
                .get("url")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())?;
            let w = logo.get("width").and_then(Value::as_u64).unwrap_or(800) as f64;
            let h = logo
                .get("height")
                .and_then(Value::as_u64)
                .unwrap_or(266)
                .max(1) as f64;
            let out_w = ((94.0 * (w / h)).round() as u32).clamp(120, 640);
            Some(format_artwork_url(
                raw,
                out_w,
                94,
                Some("bb"),
                None,
                ArtworkFormat::Webp,
                2.0,
            ))
        })
        .unwrap_or_default();

    let (mut bg_color, mut is_dark_ambient) = artist_hero_bg_color_and_dark(artist);
    let video_url = editorial_video_from_value(
        artist,
        &[
            "motionArtistFullscreen16x9",
            "motionArtistWide16x9",
            "motionArtistSingular16x9",
        ],
    )
    .unwrap_or_default();
    if !hero_artwork_url.is_empty() || !video_url.is_empty() {
        if bg_color.is_empty() {
            bg_color = "#1f1f1f".into();
        }
        is_dark_ambient = true;
    }

    let page = PageData {
        title: artist_name,
        subtitle: artist
            .pointer("/attributes/genreNames/0")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        artwork_url: artist_portrait_url,
        hero_artwork_url,
        logo_artwork_url,
        video_url,
        video_url_mobile: editorial_video_from_value(
            artist,
            &[
                "motionArtistSquare1x1",
                "motionArtistFullscreen16x9",
                "motionArtistWide16x9",
            ],
        )
        .unwrap_or_default(),
        bg_color,
        key_color,
        is_dark_ambient,
        editorial_notes: attr_str(artist, "plainEditorialNotes"),
        resource_id: id.to_owned(),
        resource_kind: "artists".into(),
        share_url: attr_str(artist, "url"),
        shelves,
        ..Default::default()
    };
    Ok(page)
}

pub async fn fetch_music_video(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "artists,albums")
        .param("views", "more-by-artist,more-in-genre")
        .param("extend", "editorialNotes");
    let body = client
        .get_json(&format!("/v1/catalog/{sf}/music-videos/{id}"), &q)
        .await?;
    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let mv = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/catalog/{sf}/music-videos/{id}")))?;

    let (bg_color, is_dark_ambient) = bg_color_and_dark(mv);
    let mv_artist_id = mv
        .pointer("/relationships/artists/data/0/id")
        .and_then(Value::as_str)
        .map(ToOwned::to_owned)
        .or_else(|| {
            mapper
                .related(mv, "artists")
                .first()
                .and_then(|a| a.get("id").and_then(Value::as_str))
                .map(ToOwned::to_owned)
        })
        .unwrap_or_default();
    let mut track = track_from_value(mv, 1);
    if track.artist_id.is_empty() && !mv_artist_id.is_empty() {
        track.artist_id = mv_artist_id.clone();
    }
    let mut shelves = Vec::new();
    for (view_key, fallback_title) in [
        ("more-by-artist", "More by Artist"),
        ("more-in-genre", "You Might Also Like"),
    ] {
        let mut items = view_lockups(&mapper, mv, view_key);
        for it in &mut items {
            if it.kind == "music-videos" {
                it.aspect_ratio = "wide".into();
            }
        }
        if !items.is_empty() {
            let title = mv
                .pointer(&format!("/views/{view_key}/attributes/title"))
                .and_then(Value::as_str)
                .unwrap_or(fallback_title)
                .to_owned();
            shelves.push(ShelfSection {
                id: format!("mv-{view_key}"),
                title,
                kind: "lockup".into(),
                items,
                ..Default::default()
            });
        }
    }

    let raw_art = mv
        .pointer("/attributes/artwork/url")
        .and_then(Value::as_str)
        .unwrap_or("");
    let artwork_url = format_artwork_url(
        raw_art,
        640,
        360,
        Some("cc"),
        None,
        ArtworkFormat::Jpeg,
        2.0,
    );
    let mut page = PageData {
        title: attr_str(mv, "name"),
        subtitle: attr_str(mv, "artistName"),
        artist_id: mv_artist_id,
        artwork_url,
        bg_color,
        is_dark_ambient,
        editorial_notes: mv
            .pointer("/attributes/editorialNotes/standard")
            .or_else(|| mv.pointer("/attributes/editorialNotes/short"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        genre: mv
            .pointer("/attributes/genreNames/0")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        release_date: attr_str(mv, "releaseDate"),
        resource_id: id.to_owned(),
        resource_kind: mv
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("music-videos")
            .to_owned(),
        share_url: attr_str(mv, "url"),
        tracks: vec![track],
        shelves,
        ..Default::default()
    };
    hydrate_catalog_detail_user_states(client, sf, lang, "music-videos", id, &mut page).await;
    Ok(page)
}

fn view_values<'a>(
    mapper: &'a ResourceMapper,
    resource: &'a Value,
    view_name: &str,
) -> Vec<&'a Value> {
    let Some(arr) = resource
        .pointer(&format!("/views/{view_name}/data"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    arr.iter().map(|v| resolve_or_inline(mapper, v)).collect()
}

fn view_lockups(mapper: &ResourceMapper, resource: &Value, view_name: &str) -> Vec<LockupItem> {
    view_values(mapper, resource, view_name)
        .into_iter()
        .map(lockup_from_value)
        .collect()
}

fn parse_bg_hex(raw: &str) -> Option<(String, bool)> {
    let hex = raw.trim().trim_start_matches('#');
    if hex.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    let lum = 0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(b);
    Some((format!("#{hex}"), lum < 128.0))
}

fn bg_color_and_dark(v: &Value) -> (String, bool) {
    v.pointer("/attributes/artwork/bgColor")
        .and_then(Value::as_str)
        .and_then(parse_bg_hex)
        .unwrap_or_else(|| (String::new(), false))
}

fn artist_hero_bg_color_and_dark(v: &Value) -> (String, bool) {
    const HERO_BG_POINTERS: &[&str] = &[
        "/attributes/editorialVideo/motionArtistFullscreen16x9/previewFrame/bgColor",
        "/attributes/editorialVideo/motionArtistWide16x9/previewFrame/bgColor",
        "/attributes/editorialVideo/motionArtistSingular16x9/previewFrame/bgColor",
        "/attributes/editorialArtwork/centeredFullscreenBackground/bgColor",
        "/attributes/editorialArtwork/vipSquare/bgColor",
        "/attributes/hero/0/content/0/artwork/bgColor",
        "/attributes/artwork/bgColor",
    ];
    for ptr in HERO_BG_POINTERS {
        if let Some(parsed) = v
            .pointer(ptr)
            .and_then(Value::as_str)
            .and_then(parse_bg_hex)
        {
            return parsed;
        }
    }
    (String::new(), false)
}

fn resolve_or_inline<'a>(mapper: &'a ResourceMapper, item: &'a Value) -> &'a Value {
    if let (Some(id), Some(kind)) = (
        item.get("id").and_then(Value::as_str),
        item.get("type").and_then(Value::as_str),
    ) {
        if let Some(resolved) = mapper.resource(id, kind) {
            return resolved;
        }
    }
    item
}

fn attr_str(v: &Value, field: &str) -> String {
    v.get("attributes")
        .and_then(|a| a.get(field))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn artwork_from_value(v: &Value, size: u32) -> String {
    let raw = v
        .pointer("/attributes/artwork/url")
        .and_then(Value::as_str)
        .unwrap_or("");
    format_artwork_url_js(raw, size, size, Some("bb"), None, ArtworkFormat::Webp, 2.0)
}

fn lockup_artwork_from_value(v: &Value, kind: &str) -> String {
    let raw = v
        .pointer("/attributes/artwork/url")
        .and_then(Value::as_str)
        .unwrap_or("");
    let crop = match kind {
        "playlists"
        | "library-playlists"
        | "artists"
        | "library-artists"
        | "stations"
        | "curators"
        | "apple-curators"
        | "record-labels" => "cc",
        "editorial-items" => "sr",
        _ => "bf",
    };
    format_artwork_url_js(raw, 632, 632, Some(crop), None, ArtworkFormat::Webp, 1.0)
}

fn detail_static_artwork(v: &Value, size: u32) -> String {
    let raw = v
        .pointer("/attributes/editorialArtwork/staticDetailSquare/url")
        .or_else(|| v.pointer("/attributes/artwork/url"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let kind = v.get("type").and_then(Value::as_str).unwrap_or("");
    let crop = match kind {
        "playlists"
        | "library-playlists"
        | "stations"
        | "curators"
        | "apple-curators" => "cc",
        _ => "bb",
    };
    format_artwork_url_js(raw, size, size, Some(crop), None, ArtworkFormat::Webp, 2.0)
}

fn editorial_artwork_from_value(v: &Value, w: u32, h: u32) -> Option<String> {
    for key in [
        "superHeroWide",
        "storeFlowcase",
        "subscriptionHero",
        "superHeroTall",
    ] {
        if let Some(raw) = v
            .pointer(&format!("/attributes/editorialArtwork/{key}/url"))
            .and_then(Value::as_str)
        {
            return Some(format_artwork_url_js(
                raw,
                w,
                h,
                Some("sr"),
                None,
                ArtworkFormat::Webp,
                2.0,
            ));
        }
    }
    None
}

fn hero_card_artwork_from_value(v: &Value, w: u32, h: u32) -> Option<(String, bool)> {
    for (key, is_22_9) in [
        ("subscriptionHero", false),
        ("editorialCard", false),
        ("hero", false),
        ("superHeroWide", true),
        ("storeFlowcase", true),
    ] {
        if let Some(raw) = v
            .pointer(&format!("/attributes/editorialArtwork/{key}/url"))
            .and_then(Value::as_str)
        {
            if !raw.is_empty() {
                return Some((
                    format_artwork_url_js(raw, w, h, Some("sr"), None, ArtworkFormat::Webp, 2.0),
                    is_22_9,
                ));
            }
        }
    }
    None
}

fn editorial_video_from_value(v: &Value, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(url) = v
            .pointer(&format!("/attributes/editorialVideo/{key}/video"))
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
        {
            return Some(url.to_owned());
        }
    }
    None
}

fn editorial_video_with_preview(v: &Value, keys: &[&str], w: u32, h: u32) -> (String, String) {
    for key in keys {
        let Some(entry) = v.pointer(&format!("/attributes/editorialVideo/{key}")) else {
            continue;
        };
        let Some(video_url) = entry
            .get("video")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let preview = entry
            .pointer("/previewFrame/url")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|raw| format_artwork_url(raw, w, h, Some("bb"), None, ArtworkFormat::Jpeg, 2.0))
            .unwrap_or_default();
        return (video_url.to_owned(), preview);
    }
    (String::new(), String::new())
}

fn lockup_from_value(v: &Value) -> LockupItem {
    let id = v.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
    let kind = v
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let title = attr_str(v, "name");
    let subtitle = match kind.as_str() {
        "albums" | "library-albums" => attr_str(v, "artistName"),
        "playlists" | "library-playlists" => {
            let c = attr_str(v, "curatorName");
            if c.is_empty() {
                attr_str(v, "artistName")
            } else {
                c
            }
        }
        "library-playlist-folders" => "Playlist Folder".to_owned(),
        "stations" => v
            .pointer("/attributes/editorialNotes/tagline")
            .or_else(|| v.pointer("/attributes/editorialNotes/short"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        "artists" | "library-artists" => v
            .pointer("/attributes/genreNames/0")
            .and_then(Value::as_str)
            .unwrap_or("Artist")
            .to_owned(),
        "social-profiles" | "personal-social-profiles" => {
            let h = attr_str(v, "handle");
            if !h.is_empty() {
                format!("@{h}")
            } else {
                String::new()
            }
        }
        _ => attr_str(v, "artistName"),
    };
    let description = v
        .pointer("/attributes/editorialNotes/short")
        .or_else(|| v.pointer("/attributes/plainEditorialNotes/short"))
        .or_else(|| v.pointer("/attributes/description/standard"))
        .or_else(|| v.pointer("/attributes/description/short"))
        .or_else(|| v.pointer("/attributes/editorialNotes/standard"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let route_path = match kind.as_str() {
        "albums" => format!("/album/{id}"),
        "playlists" => format!("/playlist/{id}"),
        "artists" => format!("/artist/{id}"),
        "stations" => format!("/radio/{id}"),
        "songs" => v
            .pointer("/relationships/albums/data/0/id")
            .and_then(Value::as_str)
            .map(|alb_id| format!("/album/{alb_id}"))
            .unwrap_or_else(|| format!("/songs/{id}")),
        "library-albums" => format!("/library/albums/{id}"),
        "library-playlists" => format!("/library/playlist/{id}"),
        "library-artists" => format!("/library/artist/{id}"),
        "library-playlist-folders" => format!("/library/playlist-folder/{id}"),
        "music-videos" | "library-music-videos" | "uploaded-videos" => {
            format!("/music-video/{id}")
        }
        "social-profiles" => {
            let handle = attr_str(v, "handle");
            if !handle.is_empty() {
                format!("/profile/{handle}")
            } else {
                format!("/profile/{id}")
            }
        }
        _ => format!("/{kind}/{id}"),
    };
    let is_wide =
        kind == "music-videos" || kind == "uploaded-videos" || kind == "library-music-videos";
    let is_folder = kind == "library-playlist-folders";
    let share_url = attr_str(v, "url");
    let catalog_id = v
        .pointer("/relationships/catalog/data/0/id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let artwork_url = lockup_artwork_from_value(v, &kind);
    LockupItem {
        id,
        kind: kind.clone(),
        title,
        subtitle,
        eyebrow: String::new(),
        description,
        artwork_url,
        hero_artwork_url: String::new(),
        video_url: String::new(),
        video_url_mobile: String::new(),
        route_path,
        is_explicit: v
            .pointer("/attributes/contentRating")
            .and_then(Value::as_str)
            == Some("explicit"),
        aspect_ratio: if is_wide {
            "wide".into()
        } else {
            "square".into()
        },
        bg_color: format_bg_hex(v),
        hide_title: false,
        gradient_color: String::new(),
        text_color: String::new(),
        show_legibility_gradient: true,
        share_url,
        catalog_id,
        in_library: kind.starts_with("library-"),
        is_favorited: false,
        is_folder,
        can_edit: v
            .pointer("/attributes/canEdit")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        is_public: v
            .pointer("/attributes/isPublic")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    }
}

fn track_from_value(v: &Value, fallback_num: u32) -> TrackItem {
    let id = v.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
    let kind = v
        .get("type")
        .and_then(Value::as_str)
        .unwrap_or("songs")
        .to_owned();
    let track_number = v
        .pointer("/attributes/trackNumber")
        .and_then(Value::as_u64)
        .map(|n| n as u32)
        .unwrap_or(fallback_num);
    let disc_number = v
        .pointer("/attributes/discNumber")
        .and_then(Value::as_u64)
        .map(|n| n as u32)
        .unwrap_or(1);
    let duration_ms = v
        .pointer("/attributes/durationInMillis")
        .and_then(Value::as_u64)
        .unwrap_or(0);
    let preview_url = v
        .pointer("/attributes/previews/0/url")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let catalog_id = v
        .pointer("/attributes/playParams/catalogId")
        .or_else(|| v.pointer("/relationships/catalog/data/0/id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let artist_id = v
        .pointer("/relationships/artists/data/0/id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let album_id = v
        .pointer("/relationships/albums/data/0/id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let rating = v
        .pointer("/attributes/personalRating")
        .and_then(Value::as_i64)
        .map(|r| r.clamp(-1, 1) as i8)
        .unwrap_or(0);
    let in_library = v
        .pointer("/attributes/inLibrary")
        .and_then(Value::as_bool)
        .unwrap_or_else(|| kind.starts_with("library-"));
    TrackItem {
        id,
        track_number,
        disc_number,
        title: attr_str(v, "name"),
        artist_name: attr_str(v, "artistName"),
        album_name: attr_str(v, "albumName"),
        duration_ms,
        artwork_url: artwork_from_value(v, 300),
        is_explicit: v
            .pointer("/attributes/contentRating")
            .and_then(Value::as_str)
            == Some("explicit"),
        preview_url,
        in_library,
        kind,
        catalog_id,
        artist_id,
        artists: extract_artist_credits(v, None),
        album_id,
        share_url: attr_str(v, "url"),
        is_favorited: rating == 1,
        rating,
    }
}

fn extract_artist_credits(v: &Value, mapper: Option<&ResourceMapper>) -> Vec<ArtistCredit> {
    let mut out = Vec::new();
    let Some(arr) = v.pointer("/relationships/artists/data").and_then(Value::as_array) else {
        return out;
    };
    for item in arr {
        let id = item
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        if id.is_empty() {
            continue;
        }
        let typ = item
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("artists");
        let inline_name = item
            .pointer("/attributes/name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_owned();
        let name = if !inline_name.is_empty() {
            inline_name
        } else if let Some(m) = mapper {
            m.resource(&id, typ)
                .and_then(|res| res.pointer("/attributes/name").and_then(Value::as_str))
                .unwrap_or("")
                .trim()
                .to_owned()
        } else {
            String::new()
        };
        if !out.iter().any(|existing: &ArtistCredit| existing.id == id) {
            out.push(ArtistCredit { id, name });
        }
    }
    out
}

fn track_with_catalog_fallback(mapper: &ResourceMapper, v: &Value, fallback_num: u32) -> TrackItem {
    let mut t = track_from_value(v, fallback_num);
    let direct_artists = extract_artist_credits(v, Some(mapper));
    if !direct_artists.is_empty() {
        t.artists = direct_artists;
    }
    if let Some(cat) = mapper.related(v, "catalog").into_iter().next() {
        if t.catalog_id.is_empty() {
            t.catalog_id = cat
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
        }
        if t.artwork_url.is_empty() {
            t.artwork_url = artwork_from_value(cat, 300);
        }
        if t.share_url.is_empty() {
            t.share_url = attr_str(cat, "url");
        }
        if t.preview_url.is_empty() {
            t.preview_url = cat
                .pointer("/attributes/previews/0/url")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
        }
        if t.artist_id.is_empty() {
            t.artist_id = cat
                .pointer("/relationships/artists/data/0/id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
        }
        let cat_artists = extract_artist_credits(cat, Some(mapper));
        if !cat_artists.is_empty()
            && (cat_artists.iter().any(|a| !a.name.is_empty())
                || cat_artists.len() > t.artists.len()
                || t.artists.is_empty())
        {
            t.artists = cat_artists;
        }
        if t.album_id.is_empty() {
            t.album_id = cat
                .pointer("/relationships/albums/data/0/id")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
        }
        if t.duration_ms == 0 {
            t.duration_ms = cat
                .pointer("/attributes/durationInMillis")
                .and_then(Value::as_u64)
                .unwrap_or(0);
        }
    }
    t
}

async fn fetch_catalog_user_states(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    resource_type: &str,
    ids: &[&str],
) -> HashMap<String, (bool, i8)> {
    if !client.has_user_token().await || ids.is_empty() {
        return HashMap::new();
    }
    let mut out = HashMap::new();
    for chunk in ids.chunks(50) {
        let joined = chunk.join(",");
        let q = AmpQuery::new(lang)
            .param(format!("ids[{resource_type}]"), &joined)
            .param(
                format!("fields[{resource_type}]"),
                "inLibrary,personalRating",
            )
            .param("relate", "library")
            .param("omit[resource]", "autos");
        let Ok(body) = client.get_json(&format!("/v1/catalog/{sf}"), &q).await else {
            continue;
        };
        let mapper = ResourceMapper::from_response(&body);
        for res in mapper.resources_for_type(resource_type) {
            let Some(rid) = res.get("id").and_then(Value::as_str) else {
                continue;
            };
            let in_lib = res
                .pointer("/attributes/inLibrary")
                .and_then(Value::as_bool)
                .unwrap_or_else(|| !mapper.related(res, "library").is_empty());
            let rating = res
                .pointer("/attributes/personalRating")
                .and_then(Value::as_i64)
                .map(|r| r.clamp(-1, 1) as i8)
                .unwrap_or(0);
            out.insert(rid.to_owned(), (in_lib, rating));
        }
    }
    out
}

async fn fetch_library_user_states(
    client: &AmpClient,
    lang: &str,
    resource_type: &str,
    ids: &[&str],
) -> HashMap<String, i8> {
    if !client.has_user_token().await || ids.is_empty() {
        return HashMap::new();
    }
    let mut out = HashMap::new();
    for chunk in ids.chunks(50) {
        let joined = chunk.join(",");
        let q = AmpQuery::new(lang)
            .param(format!("ids[{resource_type}]"), &joined)
            .param(format!("fields[{resource_type}]"), "personalRating")
            .param("relate", "library")
            .param("omit[resource]", "autos");
        let Ok(body) = client.get_json("/v1/me/library", &q).await else {
            continue;
        };
        let mapper = ResourceMapper::from_response(&body);
        for res in mapper.resources_for_type(resource_type) {
            let Some(rid) = res.get("id").and_then(Value::as_str) else {
                continue;
            };
            let rating = res
                .pointer("/attributes/personalRating")
                .and_then(Value::as_i64)
                .map(|r| r.clamp(-1, 1) as i8)
                .unwrap_or(0);
            out.insert(rid.to_owned(), rating);
        }
    }
    out
}

async fn fetch_me_rating(
    client: &AmpClient,
    lang: &str,
    resource_type: &str,
    id: &str,
) -> Option<i8> {
    if !client.has_user_token().await || id.is_empty() {
        return None;
    }
    let q = AmpQuery::new(lang).without_format_map();
    let body = client
        .get_json(&format!("/v1/me/ratings/{resource_type}/{id}"), &q)
        .await
        .ok()?;
    body.pointer("/data/0/attributes/value")
        .and_then(Value::as_i64)
        .map(|v| v.clamp(-1, 1) as i8)
}

async fn hydrate_catalog_detail_user_states(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    resource_type: &str,
    id: &str,
    page: &mut PageData,
) {
    if !client.has_user_token().await {
        return;
    }
    let mut track_id_strings: Vec<String> = page
        .tracks
        .iter()
        .filter(|t| !t.id.is_empty())
        .map(|t| t.id.clone())
        .collect();
    for shelf in &page.shelves {
        for tr in &shelf.tracks {
            if !tr.id.is_empty() && !track_id_strings.contains(&tr.id) {
                track_id_strings.push(tr.id.clone());
            }
        }
    }
    let id_slice = [id];
    let track_id_refs: Vec<&str> = track_id_strings.iter().map(String::as_str).collect();
    let (item_states, track_states, direct_rating) = tokio::join!(
        fetch_catalog_user_states(client, sf, lang, resource_type, &id_slice),
        fetch_catalog_user_states(client, sf, lang, "songs", &track_id_refs),
        fetch_me_rating(client, lang, resource_type, id),
    );
    if let Some(&(in_lib, rating)) = item_states.get(id) {
        page.in_library = in_lib;
        page.is_favorited = rating == 1;
    }
    if !page.is_favorited && direct_rating == Some(1) {
        page.is_favorited = true;
    }
    for tr in &mut page.tracks {
        if let Some(&(in_lib, rating)) = track_states.get(&tr.id) {
            tr.in_library = in_lib;
            tr.rating = rating;
            tr.is_favorited = rating == 1;
        }
    }
    for shelf in &mut page.shelves {
        for tr in &mut shelf.tracks {
            if let Some(&(in_lib, rating)) = track_states.get(&tr.id) {
                tr.in_library = in_lib;
                tr.rating = rating;
                tr.is_favorited = rating == 1;
            }
        }
    }
}

async fn hydrate_library_detail_user_states(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    lib_kind: &str,
    lib_id: &str,
    cat_kind: &str,
    cat_id: Option<&str>,
    page: &mut PageData,
) {
    if !client.has_user_token().await {
        return;
    }
    let track_lib_ids: Vec<String> = page
        .tracks
        .iter()
        .filter(|t| t.id.starts_with("i."))
        .map(|t| t.id.clone())
        .collect();
    let track_cat_ids: Vec<String> = page
        .tracks
        .iter()
        .filter(|t| !t.catalog_id.is_empty())
        .map(|t| t.catalog_id.clone())
        .collect();
    let lib_id_slice = [lib_id];
    let track_lib_refs: Vec<&str> = track_lib_ids.iter().map(String::as_str).collect();
    let track_cat_refs: Vec<&str> = track_cat_ids.iter().map(String::as_str).collect();
    let (lib_item_states, lib_rating, cat_rating, lib_track_states, cat_track_states) = tokio::join!(
        fetch_library_user_states(client, lang, lib_kind, &lib_id_slice),
        fetch_me_rating(client, lang, lib_kind, lib_id),
        async {
            match cat_id.filter(|s| !s.is_empty()) {
                Some(cid) => fetch_me_rating(client, lang, cat_kind, cid).await,
                None => None,
            }
        },
        fetch_library_user_states(client, lang, "library-songs", &track_lib_refs),
        fetch_catalog_user_states(client, sf, lang, "songs", &track_cat_refs),
    );
    if lib_item_states.get(lib_id) == Some(&1) || lib_rating == Some(1) || cat_rating == Some(1) {
        page.is_favorited = true;
    }
    for tr in &mut page.tracks {
        if let Some(&rating) = lib_track_states.get(&tr.id) {
            tr.rating = rating;
            tr.is_favorited = rating == 1;
        }
        if !tr.is_favorited {
            if let Some(&(_, rating)) = cat_track_states.get(&tr.catalog_id) {
                tr.rating = rating;
                tr.is_favorited = rating == 1;
            }
        }
    }
}

pub async fn fetch_track_favorite_state(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    kind: &str,
    id: &str,
) -> bool {
    if !client.has_user_token().await || id.is_empty() {
        return false;
    }
    let eff_kind = if kind.is_empty() {
        if id.starts_with("i.") {
            "library-songs"
        } else {
            "songs"
        }
    } else if id.starts_with("i.") && kind == "songs" {
        "library-songs"
    } else {
        kind
    };
    if eff_kind.starts_with("library-") {
        let lib_states = fetch_library_user_states(client, lang, eff_kind, &[id]).await;
        if let Some(&rating) = lib_states.get(id) {
            return rating == 1;
        }
        return fetch_me_rating(client, lang, eff_kind, id).await == Some(1);
    }
    let states = fetch_catalog_user_states(client, sf, lang, eff_kind, &[id]).await;
    if let Some(&(_, rating)) = states.get(id) {
        return rating == 1;
    }
    fetch_me_rating(client, lang, eff_kind, id).await == Some(1)
}

pub fn local_timezone_offset() -> String {
    #[cfg(unix)]
    {
        #[repr(C)]
        struct Tm {
            tm_sec: i32,
            tm_min: i32,
            tm_hour: i32,
            tm_mday: i32,
            tm_mon: i32,
            tm_year: i32,
            tm_wday: i32,
            tm_yday: i32,
            tm_isdst: i32,
            tm_gmtoff: isize,
            tm_zone: *const i8,
        }
        unsafe extern "C" {
            fn time(tloc: *mut isize) -> isize;
            fn localtime_r(timep: *const isize, result: *mut Tm) -> *mut Tm;
        }
        unsafe {
            let now = time(std::ptr::null_mut());
            let mut tm = std::mem::zeroed::<Tm>();
            if !localtime_r(&now, &mut tm).is_null() {
                let total_mins = (tm.tm_gmtoff / 60) as i32;
                let sign = if total_mins >= 0 { '+' } else { '-' };
                let abs = total_mins.abs();
                return format!("{sign}{:02}:{:02}", abs / 60, abs % 60);
            }
        }
    }
    "+00:00".into()
}


pub async fn fetch_home_recommendations(
    client: &AmpClient,
    lang: &str,
) -> Result<PageData, ApiError> {
    let tz = local_timezone_offset();
    let q = AmpQuery::new(lang)
        .param("name", "listen-now")
        .param("platform", "web")
        .param("timezone", tz)
        .param("extend[playlists]", "artistNames")
        .param("include[albums]", "artists")
        .param("include[library-playlists]", "catalog")
        .param("include[stations]", "radio-show")
        .param("include[personal-recommendation]", "primary-content")
        .param("fields[artists]", "name,artwork,url")
        .param("omit[resource]", "autos")
        .param("extend[stations]", "airTime,supportsAirTimeUpdates")
        .param("meta[stations]", "inflectionPoints")
        .add_to_set(
            "extend",
            &[
                "editorialArtwork",
                "editorialVideo",
                "plainEditorialCard",
                "plainEditorialNotes",
            ],
        )
        .add_to_set(
            "displayFilter[kind]",
            &[
                "MusicCircleCoverShelf",
                "MusicConcertsEmptyShelf",
                "MusicCoverGrid",
                "MusicCoverShelf",
                "MusicNotesHeroShelf",
                "MusicSocialCardShelf",
                "MusicSuperHeroShelf",
            ],
        )
        .add_to_set("sparse", &["library-albums", "library-playlists"])
        .add_to_set(
            "types",
            &[
                "activities",
                "albums",
                "apple-curators",
                "artists",
                "concerts",
                "curators",
                "editorial-items",
                "library-albums",
                "library-playlists",
                "music-movies",
                "music-videos",
                "playlists",
                "social-profiles",
                "social-upsells",
                "songs",
                "stations",
                "tv-episodes",
                "tv-shows",
                "uploaded-audios",
                "uploaded-videos",
            ],
        )
        .add_to_set("with", &["library", "social", "friendsMix"]);

    let body = client.get_json("/v1/me/recommendations", &q).await?;
    if body.pointer("/meta/account").and_then(Value::as_str) == Some("OnboardingRequired") {
        return Ok(PageData {
            title: "Home".into(),
            subtitle: "Personalize Apple Music to get started.".into(),
            ..Default::default()
        });
    }
    Ok(parse_recommendations_page(&body))
}

fn format_bg_hex(v: &Value) -> String {
    let raw = v
        .pointer("/attributes/artwork/bgColor")
        .or_else(|| v.pointer("/attributes/editorialArtwork/superHeroTall/bgColor"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if raw.is_empty() {
        return String::new();
    }
    if raw.starts_with('#') {
        raw.to_owned()
    } else {
        format!("#{raw}")
    }
}

fn playlist_artist_names(v: &Value) -> String {
    if let Some(arr) = v
        .pointer("/attributes/artistNames")
        .and_then(Value::as_array)
    {
        let names: Vec<&str> = arr.iter().filter_map(Value::as_str).collect();
        if !names.is_empty() {
            return names.join(", ");
        }
    }
    v.pointer("/attributes/artistNames")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned()
}

fn recommendation_contents_with_meta<'a>(
    mapper: &'a ResourceMapper,
    rec: &'a Value,
) -> Vec<(&'a Value, Option<&'a Value>)> {
    let rel_key = if rec.pointer("/relationships/contents/data").is_some() {
        "contents"
    } else {
        "primary-content"
    };
    let mut out = Vec::new();
    let Some(data) = rec
        .pointer(&format!("/relationships/{rel_key}/data"))
        .and_then(Value::as_array)
    else {
        return out;
    };

    let is_group = rec
        .pointer("/attributes/isGroupRecommendation")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    for entry in data {
        let Some(id) = entry.get("id").and_then(Value::as_str) else {
            continue;
        };
        let Some(kind) = entry.get("type").and_then(Value::as_str) else {
            continue;
        };
        let Some(res) = mapper.resource(id, kind) else {
            continue;
        };
        if is_group && kind == "personal-recommendation" {
            out.extend(recommendation_contents_with_meta(mapper, res));
        } else {
            out.push((res, entry.get("meta")));
        }
    }
    out
}

pub fn parse_recommendations_page(body: &Value) -> PageData {
    let mapper = ResourceMapper::from_response(body);
    let idents = extract_data_identifiers(body);
    let mut shelves = Vec::new();

    for ident in idents {
        let Some(rec) = mapper.resource(&ident.id, &ident.resource_type) else {
            continue;
        };
        let title = rec
            .pointer("/attributes/title/stringForDisplay")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned();
        let display_kind = rec
            .pointer("/attributes/display/kind")
            .and_then(Value::as_str)
            .unwrap_or("");
        let has_explanation = rec
            .pointer("/attributes/display/decorations")
            .and_then(Value::as_array)
            .is_some_and(|arr| arr.iter().any(|v| v.as_str() == Some("explanation")));

        let contents = recommendation_contents_with_meta(&mapper, rec);
        if contents.is_empty() {
            continue;
        }

        let rec_reason = rec
            .pointer("/attributes/reason/stringForDisplay")
            .and_then(Value::as_str)
            .unwrap_or("");

        let is_super_hero = display_kind == "MusicSuperHeroShelf";
        let is_powerswoosh =
            display_kind == "MusicNotesHeroShelf" || display_kind == "MusicCardShelf";
        let is_circle =
            display_kind == "MusicCircleCoverShelf" || display_kind == "MusicCircleCoverGrid";
        let is_horizontal_grid = display_kind == "MusicHorizontalLockupGrid";

        let items: Vec<LockupItem> = contents
            .into_iter()
            .filter_map(|(item, meta)| {
                let mut l = lockup_from_value(item);
                let cat = mapper.related(item, "catalog").into_iter().next();

                if l.artwork_url.is_empty() {
                    if let Some(c) = cat {
                        l.artwork_url = if is_powerswoosh {
                            artwork_from_value(c, 600)
                        } else {
                            lockup_artwork_from_value(c, &l.kind)
                        };
                    }
                } else if is_powerswoosh {
                    let hi = artwork_from_value(item, 500);
                    if !hi.is_empty() {
                        l.artwork_url = hi;
                    }
                }

                if l.bg_color.is_empty() {
                    l.bg_color = format_bg_hex(item);
                }
                if l.bg_color.is_empty() {
                    if let Some(c) = cat {
                        l.bg_color = format_bg_hex(c);
                    }
                }

                if l.subtitle.is_empty() {
                    let artists_str = playlist_artist_names(item);
                    if !artists_str.is_empty() {
                        l.subtitle = artists_str;
                    } else if let Some(sub) = meta
                        .and_then(|m| m.pointer("/subtitle/stringForDisplay"))
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                    {
                        l.subtitle = sub.to_owned();
                    } else if let Some(c) = cat {
                        let cat_cur = attr_str(c, "curatorName");
                        l.subtitle = if !cat_cur.is_empty() {
                            cat_cur
                        } else {
                            playlist_artist_names(c)
                        };
                    }
                }

                if l.kind == "social-upsells" {
                    if l.title.is_empty() {
                        l.title = "Find Friends".into();
                    }
                    if l.subtitle.is_empty() {
                        l.subtitle = "See what your friends are listening to".into();
                    }
                    l.route_path = "/profile/me".into();
                }

                if l.kind == "concerts" {
                    if l.title.is_empty() {
                        l.title = "Upcoming Concert".into();
                    }
                    l.route_path = if !l.id.is_empty() {
                        format!("/concerts/{}", l.id)
                    } else {
                        "/concerts".into()
                    };
                }

                if is_super_hero {
                    let (hero_url, is_22_9) = hero_card_artwork_from_value(item, 960, 540)
                        .or_else(|| cat.and_then(|c| hero_card_artwork_from_value(c, 960, 540)))
                        .unwrap_or_else(|| (l.artwork_url.clone(), false));
                    l.hero_artwork_url = hero_url;
                    if l.description.is_empty() {
                        if let Some(c) = cat {
                            l.description = lockup_from_value(c).description;
                        }
                    }
                    let v_keys: &[&str] = if is_22_9 {
                        &["motionWideVideo21x9", "motionMediumVideo16x9"]
                    } else {
                        &["motionMediumVideo16x9"]
                    };
                    l.video_url = editorial_video_from_value(item, v_keys)
                        .or_else(|| cat.and_then(|c| editorial_video_from_value(c, v_keys)))
                        .unwrap_or_default();
                    l.video_url_mobile = editorial_video_from_value(
                        item,
                        &["motionTallVideo3x4", "motionMediumVideo16x9"],
                    )
                    .or_else(|| {
                        cat.and_then(|c| {
                            editorial_video_from_value(
                                c,
                                &["motionTallVideo3x4", "motionMediumVideo16x9"],
                            )
                        })
                    })
                    .unwrap_or_default();
                    l.aspect_ratio = if is_22_9 {
                        "super_hero_wide".into()
                    } else {
                        "wide".into()
                    };
                } else if is_powerswoosh {
                    let item_reason = meta
                        .and_then(|m| m.pointer("/reason/stringForDisplay"))
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if !item_reason.is_empty() {
                        l.eyebrow = item_reason.to_owned();
                    } else if has_explanation && !rec_reason.is_empty() {
                        l.eyebrow = rec_reason.to_owned();
                    }

                    let card_key = meta
                        .and_then(|m| m.get("editorialCard"))
                        .and_then(Value::as_str);
                    let editorial_card = card_key.and_then(|k| {
                        item.pointer(&format!("/attributes/plainEditorialCard/{k}"))
                            .or_else(|| {
                                cat.and_then(|c| {
                                    c.pointer(&format!("/attributes/plainEditorialCard/{k}"))
                                })
                            })
                    });

                    let tall_motion_obj = editorial_card
                        .and_then(|ec| ec.pointer("/editorialVideo/motionTallVideo3x4"))
                        .or_else(|| item.pointer("/attributes/editorialVideo/motionTallVideo3x4"))
                        .or_else(|| {
                            cat.and_then(|c| {
                                c.pointer("/attributes/editorialVideo/motionTallVideo3x4")
                            })
                        });

                    let tall_static_obj = editorial_card
                        .and_then(|ec| ec.pointer("/editorialArtwork/superHeroTall"))
                        .or_else(|| item.pointer("/attributes/editorialArtwork/superHeroTall"))
                        .or_else(|| {
                            cat.and_then(|c| {
                                c.pointer("/attributes/editorialArtwork/superHeroTall")
                            })
                        });

                    let is_portrait_frame = |frame: &Value| -> bool {
                        let w = frame.get("width").and_then(Value::as_u64).unwrap_or(0);
                        let h = frame.get("height").and_then(Value::as_u64).unwrap_or(0);
                        if w > 0 && h > 0 {
                            h * 10 > w * 11
                        } else {
                            true
                        }
                    };
                    let tall_motion_obj = tall_motion_obj
                        .filter(|o| o.get("previewFrame").map(is_portrait_frame).unwrap_or(true));
                    let tall_static_obj = tall_static_obj.filter(|o| is_portrait_frame(o));

                    let tall_motion_url = tall_motion_obj
                        .and_then(|o| o.pointer("/previewFrame/url"))
                        .and_then(Value::as_str);
                    let tall_static_url = tall_static_obj
                        .and_then(|o| o.get("url"))
                        .and_then(Value::as_str);

                    let tall_video = tall_motion_obj
                        .and_then(|o| o.get("video"))
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);

                    let square_video_obj = item
                        .pointer("/attributes/editorialVideo/motionSquareVideo1x1")
                        .or_else(|| {
                            cat.and_then(|c| {
                                c.pointer("/attributes/editorialVideo/motionSquareVideo1x1")
                            })
                        });

                    let square_video = square_video_obj
                        .and_then(|o| o.get("video"))
                        .and_then(Value::as_str)
                        .filter(|s| !s.is_empty())
                        .map(str::to_owned);

                    // ONLY omit title on charts, personal-mix, or replay playlists
                    // (whose cover art already contains the baked-in title typography).
                    if l.kind == "playlists" || l.kind == "library-playlists" {
                        let is_chart = item
                            .pointer("/attributes/isChart")
                            .or_else(|| cat.and_then(|c| c.pointer("/attributes/isChart")))
                            .and_then(Value::as_bool)
                            .unwrap_or(false);
                        let pl_type = item
                            .pointer("/attributes/playlistType")
                            .or_else(|| cat.and_then(|c| c.pointer("/attributes/playlistType")))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        if is_chart || pl_type == "personal-mix" || pl_type == "replay" {
                            l.hide_title = true;
                        }
                    }

                    let norm_hex = |raw: &str| -> String {
                        let t = raw.trim();
                        if t.is_empty() {
                            String::new()
                        } else if t.starts_with('#') {
                            t.to_owned()
                        } else {
                            format!("#{t}")
                        }
                    };

                    if tall_static_url.is_some() || tall_motion_url.is_some() {
                        if let Some(tall) = tall_static_url.or(tall_motion_url) {
                            let crop = if tall.contains("{c}") {
                                Some("sr")
                            } else {
                                None
                            };
                            l.hero_artwork_url = format_artwork_url(
                                tall,
                                450,
                                600,
                                crop,
                                None,
                                ArtworkFormat::Jpeg,
                                2.0,
                            );
                        }
                        l.aspect_ratio = "tall".into();
                        l.video_url = tall_video.unwrap_or_default();

                        let text_hex = tall_motion_obj
                            .and_then(|o| o.pointer("/previewFrame/textGradient/0"))
                            .or_else(|| tall_static_obj.and_then(|o| o.pointer("/textGradient/0")))
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        l.text_color = norm_hex(text_hex);

                        let grad_hex = tall_motion_obj
                            .and_then(|o| {
                                o.pointer("/previewFrame/gradient/color")
                                    .or_else(|| o.pointer("/previewFrame/bgColor"))
                            })
                            .or_else(|| {
                                tall_static_obj.and_then(|o| {
                                    o.pointer("/gradient/color").or_else(|| o.get("bgColor"))
                                })
                            })
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        l.gradient_color = if !grad_hex.is_empty() {
                            norm_hex(grad_hex)
                        } else {
                            l.bg_color.clone()
                        };

                        l.show_legibility_gradient = if let Some(ec) = editorial_card {
                            ec.pointer("/display/decorations")
                                .and_then(Value::as_array)
                                .map(|arr| arr.iter().any(|v| v.as_str() == Some("gradient")))
                                .unwrap_or(true)
                        } else {
                            true
                        };
                    } else {
                        l.aspect_ratio = "chin".into();
                        l.video_url = square_video.unwrap_or_default();
                        if l.bg_color.is_empty() {
                            if let Some(bg) = square_video_obj
                                .and_then(|o| o.pointer("/previewFrame/bgColor"))
                                .and_then(Value::as_str)
                            {
                                l.bg_color = norm_hex(bg);
                            }
                        }
                        l.show_legibility_gradient = true;
                    }
                }

                if l.title.is_empty() && l.artwork_url.is_empty() {
                    None
                } else {
                    Some(l)
                }
            })
            .collect();

        if items.is_empty() {
            continue;
        }

        let shelf_kind = if is_super_hero {
            "hero"
        } else if is_powerswoosh {
            "powerswoosh"
        } else if is_circle {
            "circle_lockup"
        } else if is_horizontal_grid {
            "two_row_lockup"
        } else {
            "lockup"
        };

        let primary_ref = rec.pointer("/relationships/primary-content/data/0");
        let primary_res = primary_ref.and_then(|p| {
            let pid = p.get("id").and_then(Value::as_str)?;
            let pkind = p.get("type").and_then(Value::as_str)?;
            mapper.resource(pid, pkind)
        });
        let (header_eyebrow, final_title, header_artwork_url, header_artwork_kind) =
            if let Some(pres) = primary_res {
                let pname = attr_str(pres, "name");
                let pkind = primary_ref
                    .and_then(|p| p.get("type").and_then(Value::as_str))
                    .unwrap_or("")
                    .to_owned();
                let part = artwork_from_value(pres, 120);
                if let Some(rest) = title
                    .strip_prefix("More from ")
                    .or_else(|| title.strip_prefix("More From "))
                {
                    (
                        "More From".to_owned(),
                        if !pname.is_empty() {
                            pname
                        } else {
                            rest.to_owned()
                        },
                        part,
                        pkind,
                    )
                } else if let Some(rest) = title.strip_prefix("More Like ") {
                    (
                        "More Like".to_owned(),
                        if !pname.is_empty() {
                            pname
                        } else {
                            rest.to_owned()
                        },
                        part,
                        pkind,
                    )
                } else {
                    (String::new(), title.clone(), part, pkind)
                }
            } else {
                (String::new(), title.clone(), String::new(), String::new())
            };

        let rec_kind = attr_str(rec, "kind");
        let has_api_see_all = rec
            .pointer("/relationships/see-all/data/0/href")
            .and_then(Value::as_str)
            .is_some_and(|s| !s.is_empty())
            || rec
                .pointer("/relationships/contents/next")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty());

        let mut see_all_route = shelf_see_all_route(rec);
        if see_all_route.is_empty() {
            if let Some(pres) = primary_res {
                let p_route = lockup_from_value(pres).route_path;
                if !p_route.is_empty() {
                    see_all_route = p_route;
                }
            }
        }
        if see_all_route.is_empty()
            && !ident.id.is_empty()
            && (has_api_see_all || rec_kind == "recently-played")
        {
            see_all_route = format!("/recommendations/{}/see-all", ident.id);
        }

        let show_chevron = if is_powerswoosh {
            false
        } else {
            !see_all_route.is_empty() || final_title.starts_with("New Releases")
        };

        shelves.push(ShelfSection {
            id: ident.id,
            title: final_title,
            kind: shelf_kind.into(),
            items,
            tracks: Vec::new(),
            header_eyebrow,
            header_artwork_url,
            header_artwork_kind,
            hide_chevron: !show_chevron,
            see_all_route,
        });
    }

    PageData {
        title: "Home".into(),
        shelves,
        ..Default::default()
    }
}

pub async fn fetch_home_upsell(
    client: &AmpClient,
    sf: &str,
    lang: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("serviceType", "music")
        .param("placement", "ListenNow")
        .param("limit", "2");

    let upsell_res = client
        .get_json(&format!("/v1/engagement/{sf}/upsell/marketing-items"), &q)
        .await;

    let mut page = PageData {
        title: "Home".into(),
        subtitle: "Listen anywhere with Apple Music.".into(),
        ..Default::default()
    };

    if let Ok(body) = upsell_res {
        let mapper = ResourceMapper::from_response(&body);
        for item in mapper.resources_for_type("marketing-items") {
            if let Some(title) = item
                .pointer("/attributes/title")
                .or_else(|| item.pointer("/attributes/headline"))
                .and_then(Value::as_str)
            {
                if !title.is_empty() {
                    page.editorial_notes = title.to_owned();
                }
            }
            if let Some(sub) = item
                .pointer("/attributes/subtitle")
                .or_else(|| item.pointer("/attributes/body"))
                .and_then(Value::as_str)
            {
                if !sub.is_empty() {
                    page.subtitle = sub.to_owned();
                }
            }
            let art = artwork_from_value(item, 600);
            if !art.is_empty() && page.hero_artwork_url.is_empty() {
                page.hero_artwork_url = art;
            }
        }
    }

    if let Ok(new_page) = fetch_new_page(client, sf, lang).await {
        page.shelves = new_page.shelves.into_iter().take(4).collect();
    }

    Ok(page)
}


const LIBRARY_ALBUM_FIELDS: &str =
    "artistName,artistUrl,artwork,contentRating,editorialArtwork,name,playParams,releaseDate,url";

pub async fn fetch_library_recently_added(
    client: &AmpClient,
    lang: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("limit", "25")
        .param("includeOnly", "catalog,artists")
        .param("include[library-albums]", "catalog,artists")
        .param("include[library-artists]", "catalog")
        .param("fields[artists]", "name,url")
        .param("fields[albums]", LIBRARY_ALBUM_FIELDS)
        .param("omit[resource]", "autos");

    let body = client.get_json("/v1/me/library/recently-added", &q).await?;
    let items = map_library_items(&body);
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "library-recently-added".into(),
            title: "Recently Added".into(),
            kind: "lockup".into(),
            items,
            tracks: Vec::new(),
            ..Default::default()
        }]
    };
    Ok(PageData {
        title: "Recently Added".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_library_artists(
    client: &AmpClient,
    lang: &str,
    sort: Option<&str>,
) -> Result<PageData, ApiError> {
    let mut q = AmpQuery::new(lang)
        .param("offset", "0")
        .param("limit", "100")
        .param("include", "catalog")
        .param("meta", "sorts");
    if let Some(s) = sort.filter(|s| !s.is_empty()) {
        q = q.param("sort", s);
    }

    let body = client.get_json("/v1/me/library/artists", &q).await?;
    let items = map_library_items(&body);
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "library-artists".into(),
            title: "Artists".into(),
            kind: "lockup".into(),
            items,
            tracks: Vec::new(),
            ..Default::default()
        }]
    };
    Ok(PageData {
        title: "Artists".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_library_artist_detail(
    client: &AmpClient,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let encoded_id = url::form_urlencoded::byte_serialize(id.as_bytes()).collect::<String>();
    let q = AmpQuery::new(lang)
        .param("omit[resource]", "autos")
        .param("include[library-artists]", "albums,catalog")
        .param("include[library-albums]", "catalog")
        .param("fields[library-artists]", "classicalUrl,name,url")
        .param("fields[albums]", LIBRARY_ALBUM_FIELDS);

    let body = client
        .get_json(&format!("/v1/me/library/artists/{encoded_id}"), &q)
        .await?;
    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let artist = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| {
            mapper
                .resources_for_type("library-artists")
                .into_iter()
                .next()
        })
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/me/library/artists/{id}")))?;

    let albums: Vec<LockupItem> = mapper
        .related(artist, "albums")
        .into_iter()
        .map(|alb| {
            let mut l = lockup_from_value(alb);
            let cat = mapper.related(alb, "catalog").into_iter().next();
            if l.artwork_url.is_empty() {
                if let Some(c) = cat {
                    l.artwork_url = artwork_from_value(c, 300);
                }
            }
            if l.catalog_id.is_empty() {
                if let Some(c) = cat {
                    l.catalog_id = c.get("id").and_then(Value::as_str).unwrap_or("").to_owned();
                }
            }
            let rel = attr_str(alb, "releaseDate");
            let rel = if rel.is_empty() {
                cat.map(|c| attr_str(c, "releaseDate")).unwrap_or_default()
            } else {
                rel
            };
            if rel.len() >= 4 {
                l.subtitle = rel[..4].to_owned();
            }
            l
        })
        .collect();
    let shelves = if albums.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "library-artist-albums".into(),
            title: "Albums".into(),
            kind: "lockup".into(),
            items: albums,
            tracks: Vec::new(),
            ..Default::default()
        }]
    };

    let cat_artist = mapper.related(artist, "catalog").into_iter().next();
    let (bg_color, is_dark_ambient) = cat_artist
        .map(artist_hero_bg_color_and_dark)
        .unwrap_or_else(|| artist_hero_bg_color_and_dark(artist));
    let art = cat_artist
        .map(|c| artwork_from_value(c, 300))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| artwork_from_value(artist, 300));
    let hero_art = cat_artist
        .and_then(|c| editorial_artwork_from_value(c, 1200, 480))
        .unwrap_or_else(|| art.clone());

    Ok(PageData {
        title: attr_str(artist, "name"),
        artwork_url: art,
        hero_artwork_url: hero_art,
        bg_color,
        is_dark_ambient,
        resource_id: id.to_owned(),
        resource_kind: "library-artists".into(),
        catalog_id: cat_artist
            .and_then(|c| c.get("id"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        share_url: cat_artist
            .map(|c| attr_str(c, "url"))
            .unwrap_or_else(|| attr_str(artist, "url")),
        in_library: true,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_library_albums(
    client: &AmpClient,
    lang: &str,
    sort: Option<&str>,
) -> Result<PageData, ApiError> {
    let mut q = AmpQuery::new(lang)
        .param("offset", "0")
        .param("limit", "100")
        .param("includeOnly", "catalog,artists")
        .param("include[library-albums]", "catalog,artists")
        .param("include[albums]", "artists")
        .param("fields[artists]", "name,url")
        .param("fields[albums]", LIBRARY_ALBUM_FIELDS)
        .param("meta", "sorts");
    if let Some(s) = sort.filter(|s| !s.is_empty()) {
        q = q.param("sort", s);
    }

    let body = client.get_json("/v1/me/library/albums", &q).await?;
    let items = map_library_items(&body);
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "library-albums".into(),
            title: "Albums".into(),
            kind: "lockup".into(),
            items,
            tracks: Vec::new(),
            ..Default::default()
        }]
    };
    Ok(PageData {
        title: "Albums".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_library_album_detail(
    client: &AmpClient,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    fetch_library_album_detail_for_storefront(client, "us", lang, id).await
}

pub async fn fetch_library_album_detail_for_storefront(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("includeOnly", "catalog,artists,tracks")
        .param("include[library-albums]", "artists,tracks,catalog")
        .param("include[library-songs]", "catalog,artists")
        .param("include[albums]", "artists,tracks")
        .param("fields[artists]", "name,url")
        .add_to_set(
            "extend[albums]",
            &["editorialArtwork", "editorialVideo", "extendedAssetUrls"],
        );

    let body = client
        .get_json(&format!("/v1/me/library/albums/{id}"), &q)
        .await?;
    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let album = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/me/library/albums/{id}")))?;

    let cat_album = mapper.related(album, "catalog").into_iter().next();
    let lib_artist_id = cat_album
        .and_then(|c| {
            c.pointer("/relationships/artists/data/0/id")
                .and_then(Value::as_str)
        })
        .or_else(|| {
            album
                .pointer("/relationships/artists/data/0/id")
                .and_then(Value::as_str)
        })
        .map(ToOwned::to_owned)
        .unwrap_or_default();
    let cat_album_id = cat_album
        .and_then(|c| c.get("id").and_then(Value::as_str))
        .unwrap_or(id);
    let tracks: Vec<TrackItem> = mapper
        .related(album, "tracks")
        .into_iter()
        .enumerate()
        .map(|(i, v)| {
            let mut t = track_with_catalog_fallback(&mapper, v, (i + 1) as u32);
            if t.album_id.is_empty() {
                t.album_id = cat_album_id.to_owned();
            }
            if t.artist_id.is_empty() && !lib_artist_id.is_empty() {
                t.artist_id = lib_artist_id.clone();
            }
            t
        })
        .collect();
    let (bg_color, is_dark_ambient) = cat_album
        .map(bg_color_and_dark)
        .unwrap_or_else(|| bg_color_and_dark(album));
    let art = cat_album
        .map(|c| artwork_from_value(c, 300))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| artwork_from_value(album, 300));

    let video_url = cat_album
        .and_then(|c| editorial_video_from_value(c, &["motionDetailSquare"]))
        .or_else(|| editorial_video_from_value(album, &["motionDetailSquare"]))
        .unwrap_or_default();
    let video_url_mobile = cat_album
        .and_then(|c| editorial_video_from_value(c, &["motionDetailTall", "motionDetailSquare"]))
        .or_else(|| editorial_video_from_value(album, &["motionDetailTall", "motionDetailSquare"]))
        .unwrap_or_default();
    let hi_art = cat_album
        .map(|c| detail_static_artwork(c, 600))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let a = detail_static_artwork(album, 600);
            if a.is_empty() { art } else { a }
        });

    let mut page = PageData {
        title: attr_str(album, "name"),
        subtitle: attr_str(album, "artistName"),
        artist_id: lib_artist_id,
        artwork_url: hi_art,
        video_url,
        video_url_mobile,
        bg_color,
        is_dark_ambient,
        genre: album
            .pointer("/attributes/genreNames/0")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        release_date: attr_str(album, "releaseDate"),
        copyright: cat_album
            .map(|c| attr_str(c, "copyright"))
            .unwrap_or_default(),
        resource_id: id.to_owned(),
        resource_kind: "library-albums".into(),
        catalog_id: cat_album
            .and_then(|c| c.get("id"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        share_url: cat_album
            .map(|c| attr_str(c, "url"))
            .unwrap_or_else(|| attr_str(album, "url")),
        in_library: true,
        tracks,
        ..Default::default()
    };
    let cat_id = cat_album.and_then(|c| c.get("id")).and_then(Value::as_str);
    hydrate_library_detail_user_states(
        client,
        sf,
        lang,
        "library-albums",
        id,
        "albums",
        cat_id,
        &mut page,
    )
    .await;
    Ok(page)
}

pub async fn fetch_library_songs(
    client: &AmpClient,
    lang: &str,
    sort: Option<&str>,
) -> Result<PageData, ApiError> {
    let mut q = AmpQuery::new(lang)
        .param("offset", "0")
        .param("limit", "100")
        .param("meta", "sorts")
        .param("include[library-songs]", "albums,artists,catalog");
    if let Some(s) = sort.filter(|s| !s.is_empty()) {
        q = q.param("sort", s);
    }

    let body = client.get_json("/v1/me/library/songs", &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let mut tracks: Vec<TrackItem> = extract_data_identifiers(&body)
        .into_iter()
        .enumerate()
        .filter_map(|(i, ident)| {
            let res = mapper.resource(&ident.id, &ident.resource_type)?;
            Some(track_with_catalog_fallback(&mapper, res, (i + 1) as u32))
        })
        .collect();

    let lib_ids: Vec<String> = tracks
        .iter()
        .filter(|t| t.id.starts_with("i."))
        .map(|t| t.id.clone())
        .collect();
    let lib_refs: Vec<&str> = lib_ids.iter().map(String::as_str).collect();
    let ratings = fetch_library_user_states(client, lang, "library-songs", &lib_refs).await;
    for tr in &mut tracks {
        if let Some(&r) = ratings.get(&tr.id) {
            tr.rating = r;
            tr.is_favorited = r == 1;
        }
    }

    Ok(PageData {
        title: "Songs".into(),
        tracks,
        ..Default::default()
    })
}

pub async fn fetch_library_made_for_you(
    client: &AmpClient,
    lang: &str,
    sort: Option<&str>,
) -> Result<PageData, ApiError> {
    let mut q = AmpQuery::new(lang)
        .param("filter[featured]", "made-for-you")
        .param("include", "catalog");
    if let Some(s) = sort.filter(|s| !s.is_empty()) {
        q = q.param("sort", s);
    }

    let body = client.get_json("/v1/me/library/playlists", &q).await?;
    let items = map_library_items(&body);
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "library-made-for-you".into(),
            title: "Made for You".into(),
            kind: "lockup".into(),
            items,
            tracks: Vec::new(),
            ..Default::default()
        }]
    };
    Ok(PageData {
        title: "Made for You".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_library_all_playlists(
    client: &AmpClient,
    lang: &str,
) -> Result<PageData, ApiError> {
    fetch_library_playlist_folder(client, lang, "p.playlistsroot").await
}

pub async fn fetch_library_playlist_folder(
    client: &AmpClient,
    lang: &str,
    folder_id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "catalog")
        .param("offset", "0")
        .param("extend", "hasCollaboration")
        .param("fields[playlists]", "curatorName")
        .param("omit[resource]", "autos")
        .param("extend[library-playlists]", "tags");

    let body = client
        .get_json(
            &format!("/v1/me/library/playlist-folders/{folder_id}/children"),
            &q,
        )
        .await?;
    let items = map_library_items(&body);
    let title = if folder_id == "p.playlistsroot" {
        "All Playlists".to_owned()
    } else {
        "Playlist Folder".to_owned()
    };
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: format!("library-folder-{folder_id}"),
            title: title.clone(),
            kind: "lockup".into(),
            items,
            tracks: Vec::new(),
            ..Default::default()
        }]
    };
    Ok(PageData {
        title,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_library_playlist_detail(
    client: &AmpClient,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    fetch_library_playlist_detail_for_storefront(client, "us", lang, id).await
}

pub async fn fetch_library_playlist_detail_for_storefront(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("include", "catalog,artists,tracks")
        .param("extend", "hasCollaboration,isCollaborativeHost")
        .param("extend[library-playlists]", "tags")
        .param(
            "extend[playlists]",
            "editorialArtwork,editorialVideo,extendedAssetUrls",
        )
        .param("include[library-playlists]", "catalog,tracks,playlists")
        .param("include[library-songs]", "catalog,artists")
        .param("include[playlists]", "curator")
        .param("include[songs]", "artists")
        .param(
            "fields[songs]",
            "artistUrl,artwork,contentRating,durationInMillis,url",
        )
        .param(
            "fields[music-videos]",
            "artistUrl,artwork,durationInMillis,url",
        )
        .param("art[library-music-videos:url]", "c,f")
        .param("omit[resource]", "autos")
        .param("relate", "catalog");

    let body = client
        .get_json(&format!("/v1/me/library/playlists/{id}"), &q)
        .await?;
    let mapper = ResourceMapper::from_response(&body);
    let ids = extract_data_identifiers(&body);
    let playlist = ids
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(format!("/v1/me/library/playlists/{id}")))?;

    let mut tracks: Vec<TrackItem> = mapper
        .related(playlist, "tracks")
        .into_iter()
        .enumerate()
        .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
        .collect();

    let mut next_tracks_href = playlist
        .pointer("/relationships/tracks/next")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|u| !u.is_empty())
        .map(str::to_owned);
    for _ in 0..30 {
        let Some(href) = next_tracks_href.take() else {
            break;
        };
        let Ok(next_body) = crate::extended_endpoints::fetch_next_cursor(
            client,
            crate::client::AmpHost::Default,
            &href,
            lang,
        )
        .await
        else {
            break;
        };
        let next_mapper = ResourceMapper::from_response(&next_body);
        if let Some(arr) = next_body.get("data").and_then(Value::as_array) {
            for item in arr {
                let resolved = resolve_or_inline(&next_mapper, item);
                let num = (tracks.len() + 1) as u32;
                tracks.push(track_with_catalog_fallback(&next_mapper, resolved, num));
            }
        }
        next_tracks_href = next_body
            .get("next")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|u| !u.is_empty())
            .map(str::to_owned);
    }
    let cat = mapper.related(playlist, "catalog").into_iter().next();
    let (bg_color, is_dark_ambient) = cat
        .map(bg_color_and_dark)
        .unwrap_or_else(|| bg_color_and_dark(playlist));
    let art = cat
        .map(|c| artwork_from_value(c, 300))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| artwork_from_value(playlist, 300));

    let video_url = cat
        .and_then(|c| editorial_video_from_value(c, &["motionDetailSquare"]))
        .or_else(|| editorial_video_from_value(playlist, &["motionDetailSquare"]))
        .unwrap_or_default();
    let video_url_mobile = cat
        .and_then(|c| editorial_video_from_value(c, &["motionDetailTall", "motionDetailSquare"]))
        .or_else(|| {
            editorial_video_from_value(playlist, &["motionDetailTall", "motionDetailSquare"])
        })
        .unwrap_or_default();
    let hi_art = cat
        .map(|c| detail_static_artwork(c, 600))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            let a = detail_static_artwork(playlist, 600);
            if a.is_empty() { art } else { a }
        });

    let mut page = PageData {
        title: attr_str(playlist, "name"),
        subtitle: cat
            .map(|c| attr_str(c, "curatorName"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Playlist".into()),
        artwork_url: hi_art,
        video_url,
        video_url_mobile,
        bg_color,
        is_dark_ambient,
        editorial_notes: playlist
            .pointer("/attributes/description/standard")
            .or_else(|| playlist.pointer("/attributes/description/short"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        release_date: attr_str(playlist, "lastModifiedDate"),
        resource_id: id.to_owned(),
        resource_kind: "library-playlists".into(),
        share_url: cat
            .map(|c| attr_str(c, "url"))
            .unwrap_or_else(|| attr_str(playlist, "url")),
        in_library: true,
        can_edit: playlist
            .pointer("/attributes/canEdit")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        is_public: playlist
            .pointer("/attributes/isPublic")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        tracks,
        ..Default::default()
    };
    let cat_id = cat.and_then(|c| c.get("id")).and_then(Value::as_str);
    hydrate_library_detail_user_states(
        client,
        sf,
        lang,
        "library-playlists",
        id,
        "playlists",
        cat_id,
        &mut page,
    )
    .await;
    if page.can_edit {
        if let Ok(sug_shelf) = fetch_playlist_suggested_songs_shelf(client, lang, id, &page.tracks).await {
            if !sug_shelf.tracks.is_empty() {
                page.shelves.push(sug_shelf);
            }
        }
    }
    Ok(page)
}

pub async fn fetch_playlist_suggested_songs_shelf(
    client: &AmpClient,
    lang: &str,
    playlist_id: &str,
    existing_tracks: &[TrackItem],
) -> Result<ShelfSection, ApiError> {
    let body = crate::extended_endpoints::fetch_playlist_suggested_songs(
        client,
        lang,
        playlist_id,
        false,
    )
    .await?;
    let mapper = ResourceMapper::from_response(&body);
    let existing_ids: std::collections::HashSet<&str> = existing_tracks
        .iter()
        .flat_map(|t| [t.id.as_str(), t.catalog_id.as_str()])
        .filter(|s| !s.is_empty())
        .collect();
    let mut suggested_tracks = Vec::new();
    if let Some(arr) = body.pointer("/results/suggested").and_then(Value::as_array) {
        for item in arr {
            let sid = item.get("id").and_then(Value::as_str).unwrap_or("");
            if !sid.is_empty() && existing_ids.contains(sid) {
                continue;
            }
            let resolved = resolve_or_inline(&mapper, item);
            let tr = track_with_catalog_fallback(&mapper, resolved, (suggested_tracks.len() + 1) as u32);
            if !tr.id.is_empty() && !existing_ids.contains(tr.id.as_str()) {
                suggested_tracks.push(tr);
            }
        }
    }
    Ok(ShelfSection {
        id: "playlist-suggested-songs".into(),
        title: "Suggested Songs".into(),
        kind: "suggested_songs".into(),
        items: Vec::new(),
        tracks: suggested_tracks,
        ..Default::default()
    })
}

pub async fn fetch_library_favorite_songs_mix(
    client: &AmpClient,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    fetch_library_favorite_songs_mix_for_storefront(client, "us", lang, id).await
}

pub async fn fetch_library_favorite_songs_mix_for_storefront(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang).param("filter[library-mix]", id);
    let body = client.get_json("/v1/me/library/playlists", &q).await?;
    let idents = extract_data_identifiers(&body);
    if let Some(first) = idents.first() {
        let mut page =
            fetch_library_playlist_detail_for_storefront(client, sf, lang, &first.id).await?;
        for tr in &mut page.tracks {
            tr.is_favorited = true;
            if tr.rating == 0 {
                tr.rating = 1;
            }
        }
        return Ok(page);
    }
    Ok(PageData {
        title: "Favourite Songs".into(),
        subtitle: "You need to favourite songs to get the Favourite Songs playlist".into(),
        ..Default::default()
    })
}

pub async fn fetch_library_music_videos(
    client: &AmpClient,
    lang: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("offset", "0")
        .param("limit", "100")
        .param("meta", "sorts")
        .param("include[library-music-videos]", "catalog");
    let body = client.get_json("/v1/me/library/music-videos", &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let idents = extract_data_identifiers(&body);
    let mut items = Vec::new();
    let mut tracks = Vec::new();
    for (idx, d) in idents.iter().enumerate() {
        if let Some(v) = mapper.resource(&d.id, &d.resource_type) {
            let mut item = lockup_from_value(v);
            item.aspect_ratio = "wide".into();
            items.push(item);
            tracks.push(track_with_catalog_fallback(&mapper, v, (idx + 1) as u32));
        }
    }
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "lib-music-videos".into(),
            title: "Music Videos".into(),
            kind: "lockup".into(),
            items,
            ..Default::default()
        }]
    };
    Ok(PageData {
        title: "Music Videos".into(),
        subtitle: if tracks.is_empty() {
            "Music videos you add to your library will appear here.".into()
        } else {
            format!("{} videos", tracks.len())
        },
        shelves,
        tracks,
        ..Default::default()
    })
}

pub async fn fetch_library_search(
    client: &AmpClient,
    lang: &str,
    term: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang)
        .param("term", term)
        .param("limit", "21")
        .add_to_set(
            "types",
            &[
                "library-albums",
                "library-artists",
                "library-music-videos",
                "library-playlists",
                "library-songs",
            ],
        )
        .param("include[library-artists]", "catalog")
        .param("fields[library-artists]", "url,name,artwork")
        .param("include[library-songs]", "catalog,artists")
        .param("include[songs]", "artists");

    let body = client.get_json("/v1/me/library/search", &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let mut shelves = Vec::new();

    if let Some(results) = body.get("results").and_then(Value::as_object) {
        if let Some(songs_data) = results
            .get("library-songs")
            .and_then(|s| s.get("data"))
            .and_then(Value::as_array)
        {
            let song_tracks: Vec<TrackItem> = songs_data
                .iter()
                .enumerate()
                .map(|(idx, item)| {
                    track_with_catalog_fallback(&mapper, resolve_or_inline(&mapper, item), (idx + 1) as u32)
                })
                .collect();
            if !song_tracks.is_empty() {
                shelves.push(ShelfSection {
                    id: "library-search-songs".into(),
                    title: "Songs".into(),
                    kind: "song_grid".into(),
                    items: Vec::new(),
                    tracks: song_tracks,
                    ..Default::default()
                });
            }
        }

        for (key, label) in [
            ("library-albums", "Albums"),
            ("library-artists", "Artists"),
            ("library-music-videos", "Music Videos"),
            ("library-playlists", "Playlists"),
        ] {
            let Some(data) = results
                .get(key)
                .and_then(|s| s.get("data"))
                .and_then(Value::as_array)
            else {
                continue;
            };
            let items: Vec<LockupItem> = data
                .iter()
                .map(|item| {
                    let mut l = lockup_from_value(resolve_or_inline(&mapper, item));
                    if key == "library-music-videos" {
                        l.aspect_ratio = "wide".into();
                    }
                    l
                })
                .collect();
            if !items.is_empty() {
                shelves.push(ShelfSection {
                    id: format!("library-search-{key}"),
                    title: label.into(),
                    kind: "lockup".into(),
                    items,
                    tracks: Vec::new(),
                    ..Default::default()
                });
            }
        }
    }

    Ok(PageData {
        title: format!("Results for “{term}”"),
        subtitle: "Your Library".into(),
        shelves,
        ..Default::default()
    })
}

fn map_library_items(body: &Value) -> Vec<LockupItem> {
    let mapper = ResourceMapper::from_response(body);
    extract_data_identifiers(body)
        .into_iter()
        .filter_map(|ident| {
            let res = mapper.resource(&ident.id, &ident.resource_type)?;
            let mut lockup = lockup_from_value(res);
            if let Some(cat) = mapper.related(res, "catalog").into_iter().next() {
                if lockup.artwork_url.is_empty() {
                    lockup.artwork_url = artwork_from_value(cat, 300);
                }
                if lockup.catalog_id.is_empty() {
                    lockup.catalog_id = cat
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned();
                }
            }
            Some(lockup)
        })
        .collect()
}

fn normalize_resource_type<'a>(resource_type: &'a str, id: &str) -> &'a str {
    match resource_type.trim() {
        "song" | "songs" => {
            if id.starts_with("i.") {
                "library-songs"
            } else {
                "songs"
            }
        }
        "library-song" => "library-songs",
        "album" | "albums" => {
            if id.starts_with("l.") {
                "library-albums"
            } else {
                "albums"
            }
        }
        "library-album" => "library-albums",
        "playlist" | "playlists" => {
            if id.starts_with("p.") {
                "library-playlists"
            } else {
                "playlists"
            }
        }
        "library-playlist" => "library-playlists",
        "artist" | "artists" => {
            if id.starts_with("r.") {
                "library-artists"
            } else {
                "artists"
            }
        }
        "library-artist" => "library-artists",
        "music-video" | "musicVideo" | "music-videos" => {
            if id.starts_with("i.") {
                "library-music-videos"
            } else {
                "music-videos"
            }
        }
        "library-music-video" => "library-music-videos",
        "" => {
            if id.starts_with("i.") {
                "library-songs"
            } else if id.starts_with("l.") {
                "library-albums"
            } else if id.starts_with("p.") {
                "library-playlists"
            } else if id.starts_with("r.") {
                "library-artists"
            } else {
                "songs"
            }
        }
        other => other,
    }
}

pub async fn add_to_library(
    client: &AmpClient,
    lang: &str,
    resource_type: &str,
    id: &str,
) -> Result<(), ApiError> {
    let norm_type = normalize_resource_type(resource_type, id);
    let q = AmpQuery::new(lang)
        .without_format_map()
        .param(format!("ids[{norm_type}]"), id)
        .param("representation", "ids");
    client.post_json("/v1/me/library", &q, None).await?;
    Ok(())
}

pub async fn delete_from_library(
    client: &AmpClient,
    lang: &str,
    resource_type: &str,
    id: &str,
) -> Result<(), ApiError> {
    let norm_type = normalize_resource_type(resource_type, id);
    let q = AmpQuery::new(lang).without_format_map();
    client
        .delete_json(&format!("/v1/me/library/{norm_type}/{id}"), &q)
        .await?;
    Ok(())
}

pub async fn set_favorite(
    client: &AmpClient,
    lang: &str,
    resource_type: &str,
    id: &str,
    favorited: bool,
) -> Result<(), ApiError> {
    let norm_type = normalize_resource_type(resource_type, id);
    let q = AmpQuery::new(lang)
        .without_format_map()
        .param(format!("ids[{norm_type}]"), id);
    if favorited {
        client.post_json("/v1/me/favorites", &q, None).await?;
    } else {
        client.delete_json("/v1/me/favorites", &q).await?;
    }
    Ok(())
}

pub async fn set_rating(
    client: &AmpClient,
    lang: &str,
    resource_type: &str,
    id: &str,
    value: Option<i8>,
) -> Result<(), ApiError> {
    let norm_type = normalize_resource_type(resource_type, id);
    let q = AmpQuery::new(lang).without_format_map();
    let path = format!("/v1/me/ratings/{norm_type}/{id}");
    match value {
        Some(v) => {
            let body = serde_json::json!({
                "type": "rating",
                "attributes": { "value": v }
            });
            client.put_json(&path, &q, Some(body)).await?;
        }
        None => {
            client.delete_json(&path, &q).await?;
        }
    }
    Ok(())
}

pub async fn add_to_playlist(
    client: &AmpClient,
    lang: &str,
    playlist_id: &str,
    track_id: &str,
    track_type: &str,
) -> Result<(), ApiError> {
    let norm_type = normalize_resource_type(track_type, track_id);
    let q = AmpQuery::new(lang)
        .without_format_map()
        .param("representation", "resources");
    let body = serde_json::json!({
        "data": [{ "id": track_id, "type": norm_type }]
    });
    client
        .post_json(
            &format!("/v1/me/library/playlists/{playlist_id}/tracks"),
            &q,
            Some(body),
        )
        .await?;
    Ok(())
}

pub async fn create_playlist(
    client: &AmpClient,
    lang: &str,
    name: &str,
    description: &str,
    is_public: bool,
) -> Result<Value, ApiError> {
    let mut q = AmpQuery::new(lang).without_format_map();
    if is_public {
        q = q.param("with", "shared");
    }
    let mut attrs = serde_json::Map::new();
    attrs.insert("name".into(), Value::String(name.to_owned()));
    if !description.trim().is_empty() {
        attrs.insert("description".into(), Value::String(description.to_owned()));
    }
    attrs.insert("isPublic".into(), Value::Bool(is_public));
    let body = serde_json::json!({ "attributes": attrs });
    client
        .post_json("/v1/me/library/playlists", &q, Some(body))
        .await
}

pub async fn fetch_container_tracks(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    kind: &str,
    id: &str,
) -> Result<Vec<TrackItem>, ApiError> {
    match kind {
        "albums" => Ok(fetch_album(client, sf, lang, id).await?.tracks),
        "playlists" => Ok(fetch_playlist(client, sf, lang, id).await?.tracks),
        "artists" => {
            let artist = fetch_artist(client, sf, lang, id).await?;
            Ok(artist
                .shelves
                .into_iter()
                .find(|s| !s.tracks.is_empty())
                .map(|s| s.tracks)
                .unwrap_or_default())
        }
        "library-albums" => Ok(
            fetch_library_album_detail_for_storefront(client, sf, lang, id)
                .await?
                .tracks,
        ),
        "library-playlists" => Ok(fetch_library_playlist_detail_for_storefront(
            client, sf, lang, id,
        )
        .await?
        .tracks),
        "library-artists" => {
            let artist_page = fetch_library_artist_detail(client, lang, id).await?;
            let album_ids: Vec<String> = artist_page
                .shelves
                .into_iter()
                .flat_map(|s| s.items.into_iter())
                .filter(|it| it.kind == "library-albums" && !it.id.is_empty())
                .map(|it| it.id)
                .take(4)
                .collect();
            let mut combined = Vec::new();
            for aid in album_ids {
                if let Ok(alb) =
                    fetch_library_album_detail_for_storefront(client, sf, lang, &aid).await
                {
                    combined.extend(alb.tracks);
                }
            }
            Ok(combined)
        }
        "library-music-videos" => {
            let q = AmpQuery::new(lang).param("include", "catalog,artists,albums");
            let body = client
                .get_json(&format!("/v1/me/library/music-videos/{id}"), &q)
                .await?;
            let mapper = ResourceMapper::from_response(&body);
            let tracks = extract_data_identifiers(&body)
                .into_iter()
                .filter_map(|ident| mapper.resource(&ident.id, &ident.resource_type))
                .enumerate()
                .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
                .collect();
            Ok(tracks)
        }
        "songs" => {
            let q = AmpQuery::new(lang).param("include", "albums,artists");
            let body = client
                .get_json(&format!("/v1/catalog/{sf}/songs/{id}"), &q)
                .await?;
            let mapper = ResourceMapper::from_response(&body);
            let tracks = extract_data_identifiers(&body)
                .into_iter()
                .filter_map(|ident| mapper.resource(&ident.id, &ident.resource_type))
                .enumerate()
                .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
                .collect();
            Ok(tracks)
        }
        "music-videos" => {
            let q = AmpQuery::new(lang).param("include", "artists,albums");
            let body = client
                .get_json(&format!("/v1/catalog/{sf}/music-videos/{id}"), &q)
                .await?;
            let mapper = ResourceMapper::from_response(&body);
            let tracks = extract_data_identifiers(&body)
                .into_iter()
                .filter_map(|ident| mapper.resource(&ident.id, &ident.resource_type))
                .enumerate()
                .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
                .collect();
            Ok(tracks)
        }
        "library-songs" => {
            let q = AmpQuery::new(lang).param("include", "catalog,albums,artists");
            let body = client
                .get_json(&format!("/v1/me/library/songs/{id}"), &q)
                .await?;
            let mapper = ResourceMapper::from_response(&body);
            let tracks = extract_data_identifiers(&body)
                .into_iter()
                .filter_map(|ident| mapper.resource(&ident.id, &ident.resource_type))
                .enumerate()
                .map(|(i, v)| track_with_catalog_fallback(&mapper, v, (i + 1) as u32))
                .collect();
            Ok(tracks)
        }
        "stations" => {
            let station_meta = client
                .get_json(
                    &format!("/v1/catalog/{sf}/stations/{id}"),
                    &AmpQuery::new(lang).param("include", "radio-show"),
                )
                .await
                .ok();
            let station_node = station_meta.as_ref().and_then(|b| {
                let m = ResourceMapper::from_response(b);
                extract_data_identifiers(b)
                    .first()
                    .and_then(|d| m.resource(&d.id, &d.resource_type))
                    .or_else(|| b.pointer("/data/0"))
                    .cloned()
            });
            let is_live = station_node
                .as_ref()
                .and_then(|s| s.pointer("/attributes/isLive"))
                .and_then(Value::as_bool)
                .unwrap_or(false);

            if !is_live {
                let tracks = fetch_station_next_tracks(client, lang, id).await?;
                return Ok(tracks);
            }

            let title = station_node
                .as_ref()
                .map(|s| attr_str(s, "name"))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Apple Music Radio".into());
            let artist_name = station_node
                .as_ref()
                .and_then(|s| s.pointer("/attributes/editorialNotes/tagline"))
                .and_then(Value::as_str)
                .unwrap_or("Live Radio")
                .to_owned();
            let artwork_url = station_node
                .as_ref()
                .map(|s| artwork_from_value(s, 300))
                .unwrap_or_default();
            Ok(vec![TrackItem {
                id: id.to_owned(),
                kind: "stations".into(),
                title,
                artist_name,
                album_name: "Live Radio".into(),
                artwork_url,
                ..Default::default()
            }])
        }
        _ => Ok(Vec::new()),
    }
}

pub async fn create_continuous_station(
    client: &AmpClient,
    lang: &str,
    seed_items: &[(String, String, Option<String>)],
) -> Result<(Option<String>, Vec<TrackItem>), ApiError> {
    let data: Vec<Value> = seed_items
        .iter()
        .map(|(id, kind, container_id)| {
            let item_type = match kind.as_str() {
                "library-artists" | "library-artist" => "library-artists",
                "artists" | "artist" => "artists",
                k if k.starts_with("library-") => "library-songs",
                _ => "songs",
            };
            let mut obj = serde_json::json!({
                "id": id,
                "type": item_type,
            });
            if let Some(cid) = container_id.as_deref().filter(|c| !c.is_empty()) {
                obj["meta"] = serde_json::json!({ "container": { "id": cid } });
            }
            obj
        })
        .collect();

    let q = AmpQuery::new(lang)
        .param("limit[results:tracks]", "10")
        .param("with", "tracks");
    let body = client
        .post_json(
            "/v1/me/stations/continuous",
            &q,
            Some(serde_json::json!({ "data": data })),
        )
        .await?;

    let station_id = body
        .pointer("/results/station/id")
        .or_else(|| body.pointer("/results/station/data/0/id"))
        .or_else(|| body.pointer("/data/0/id"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let tracks = parse_station_tracks(&body);
    Ok((station_id, tracks))
}

pub async fn fetch_station_next_tracks(
    client: &AmpClient,
    lang: &str,
    station_id: &str,
) -> Result<Vec<TrackItem>, ApiError> {
    let q = AmpQuery::new(lang).param("limit", "10");
    let body = client
        .post_json(
            &format!("/v1/me/stations/next-tracks/{station_id}"),
            &q,
            None,
        )
        .await?;
    Ok(parse_station_tracks(&body))
}

pub async fn fetch_track_editorial_video(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    track_id: &str,
    album_id: &str,
    kind: &str,
) -> String {
    let keys = &[
        "motionDetailSquare",
        "motionDetailTall",
        "motionSquareVideo1x1",
    ];
    if !album_id.is_empty() && !album_id.starts_with("l.") {
        let q = AmpQuery::new(lang).add_to_set("extend", &["editorialVideo"]);
        if let Ok(body) = client
            .get_json(&format!("/v1/catalog/{sf}/albums/{album_id}"), &q)
            .await
        {
            let mapper = ResourceMapper::from_response(&body);
            if let Some(alb) = extract_data_identifiers(&body)
                .first()
                .and_then(|d| mapper.resource(&d.id, &d.resource_type))
                .or_else(|| body.pointer("/data/0"))
            {
                if let Some(v) = editorial_video_from_value(alb, keys) {
                    return v;
                }
            }
        }
    }
    if album_id.starts_with("l.") {
        let q = AmpQuery::new(lang)
            .param("include", "catalog")
            .add_to_set("extend[albums]", &["editorialVideo"]);
        if let Ok(body) = client
            .get_json(&format!("/v1/me/library/albums/{album_id}"), &q)
            .await
        {
            let mapper = ResourceMapper::from_response(&body);
            for alb in mapper.resources_for_type("albums") {
                if let Some(v) = editorial_video_from_value(alb, keys) {
                    return v;
                }
            }
        }
    }
    if !track_id.is_empty() && kind != "stations" {
        let (path, q) = if track_id.starts_with("i.") || kind == "library-songs" {
            (
                format!("/v1/me/library/songs/{track_id}"),
                AmpQuery::new(lang)
                    .param("include", "catalog,albums")
                    .param("include[songs]", "albums")
                    .add_to_set("extend[albums]", &["editorialVideo"]),
            )
        } else {
            (
                format!("/v1/catalog/{sf}/songs/{track_id}"),
                AmpQuery::new(lang)
                    .param("include", "albums")
                    .add_to_set("extend[albums]", &["editorialVideo"]),
            )
        };
        if let Ok(body) = client.get_json(&path, &q).await {
            let mapper = ResourceMapper::from_response(&body);
            for alb in mapper.resources_for_type("albums") {
                if let Some(v) = editorial_video_from_value(alb, keys) {
                    return v;
                }
            }
        }
    }
    String::new()
}

fn parse_station_tracks(body: &Value) -> Vec<TrackItem> {
    let mapper = ResourceMapper::from_response(body);
    let mut idents = Vec::new();
    let track_arr = body
        .pointer("/results/tracks/data")
        .or_else(|| body.pointer("/results/tracks"))
        .or_else(|| body.pointer("/data/0/relationships/tracks/data"))
        .and_then(Value::as_array);
    if let Some(arr) = track_arr {
        for item in arr {
            if let (Some(id), Some(t)) = (
                item.get("id").and_then(Value::as_str),
                item.get("type").and_then(Value::as_str),
            ) {
                idents.push((id.to_owned(), t.to_owned()));
            }
        }
    }
    if idents.is_empty() {
        for ident in extract_data_identifiers(body) {
            idents.push((ident.id, ident.resource_type));
        }
    }
    let mut out = Vec::new();
    for (idx, (id, t)) in idents.into_iter().enumerate() {
        if let Some(res) = mapper.resource(&id, &t) {
            let mut tr = track_with_catalog_fallback(&mapper, res, (idx + 1) as u32);
            if !tr.title.is_empty() {
                if tr.artwork_url.is_empty() {
                    tr.artwork_url = artwork_from_value(res, 300);
                }
                out.push(tr);
            }
        }
    }
    out
}


pub async fn fetch_room_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let body = crate::extended_endpoints::fetch_room(client, sf, lang, id).await?;
    let mapper = ResourceMapper::from_response(&body);
    let room = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"));
    let title = room
        .map(|r| attr_str(r, "name"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Room".into());
    let items: Vec<LockupItem> = room
        .map(|r| {
            mapper
                .related(r, "contents")
                .into_iter()
                .map(lockup_from_value)
                .filter(|l| !l.title.is_empty())
                .collect()
        })
        .unwrap_or_default();
    let mut items = items;
    let mut next_href = room
        .and_then(|r| r.pointer("/relationships/contents/next"))
        .or_else(|| body.get("next"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);
    let mut seen: std::collections::HashSet<(String, String)> = items
        .iter()
        .map(|it| (it.kind.clone(), it.id.clone()))
        .collect();
    for _ in 0..3 {
        let Some(href) = next_href.take().filter(|s| !s.is_empty()) else {
            break;
        };
        let Ok(page_body) = crate::extended_endpoints::fetch_next_cursor(
            client,
            crate::client::AmpHost::Edge,
            &href,
            lang,
        )
        .await
        else {
            break;
        };
        let page_mapper = ResourceMapper::from_response(&page_body);
        for d in extract_data_identifiers(&page_body) {
            if let Some(res) = page_mapper.resource(&d.id, &d.resource_type) {
                let it = lockup_from_value(res);
                if !it.title.is_empty() && seen.insert((it.kind.clone(), it.id.clone())) {
                    items.push(it);
                }
            }
        }
        next_href = page_body
            .get("next")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
    }
    let shelves = if items.is_empty() {
        parse_grouping_shelves(&body)
    } else {
        vec![ShelfSection {
            id: format!("room-{id}"),
            title: title.clone(),
            kind: "grid".into(),
            items,
            hide_chevron: true,
            ..Default::default()
        }]
    };
    Ok(PageData {
        title,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_recommendations_see_all_page(
    client: &AmpClient,
    lang: &str,
    recommendation_id: &str,
) -> Result<PageData, ApiError> {
    let tz = local_timezone_offset();
    let body = crate::extended_endpoints::fetch_recommendations_see_all(
        client,
        lang,
        recommendation_id,
        &tz,
    )
    .await?;
    let mapper = ResourceMapper::from_response(&body);
    let rec = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| mapper.resource(recommendation_id, "personal-recommendation"))
        .or_else(|| body.pointer("/data/0"));

    let title = rec
        .and_then(|r| {
            r.pointer("/attributes/title/stringForDisplay")
                .or_else(|| r.pointer("/attributes/reason/stringForDisplay"))
                .or_else(|| r.pointer("/attributes/name"))
                .and_then(Value::as_str)
        })
        .filter(|s| !s.is_empty())
        .unwrap_or("See All")
        .to_owned();

    let mut items: Vec<LockupItem> = Vec::new();
    let mut seen: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();

    if let Some(r) = rec {
        for child in mapper.related(r, "contents") {
            let it = lockup_from_value(child);
            if !it.title.is_empty() && seen.insert((it.kind.clone(), it.id.clone())) {
                items.push(it);
            }
        }
    }
    if items.is_empty() {
        for d in extract_data_identifiers(&body) {
            if d.resource_type == "personal-recommendation" {
                continue;
            }
            if let Some(res) = mapper.resource(&d.id, &d.resource_type) {
                let it = lockup_from_value(res);
                if !it.title.is_empty() && seen.insert((it.kind.clone(), it.id.clone())) {
                    items.push(it);
                }
            }
        }
    }

    let mut next_href = rec
        .and_then(|r| r.pointer("/relationships/contents/next"))
        .or_else(|| body.get("next"))
        .and_then(Value::as_str)
        .map(ToOwned::to_owned);

    for _ in 0..4 {
        let Some(href) = next_href.take().filter(|s| !s.is_empty()) else {
            break;
        };
        let Ok(page_body) = crate::extended_endpoints::fetch_next_cursor(
            client,
            crate::client::AmpHost::Default,
            &href,
            lang,
        )
        .await
        else {
            break;
        };
        let page_mapper = ResourceMapper::from_response(&page_body);
        for d in extract_data_identifiers(&page_body) {
            if let Some(res) = page_mapper.resource(&d.id, &d.resource_type) {
                let it = lockup_from_value(res);
                if !it.title.is_empty() && seen.insert((it.kind.clone(), it.id.clone())) {
                    items.push(it);
                }
            }
        }
        next_href = page_body
            .get("next")
            .and_then(Value::as_str)
            .map(ToOwned::to_owned);
    }

    Ok(PageData {
        title: title.clone(),
        shelves: vec![ShelfSection {
            id: format!("rec-see-all-{recommendation_id}"),
            title,
            kind: "grid".into(),
            items,
            hide_chevron: true,
            ..Default::default()
        }],
        ..Default::default()
    })
}

pub async fn fetch_artist_see_all_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    artist_id: &str,
    section_id: &str,
) -> Result<PageData, ApiError> {
    let body = crate::extended_endpoints::fetch_artist_view(
        client, sf, lang, artist_id, section_id, 0, 100,
    )
    .await?;

    let default_title = match section_id {
        "top-songs" => "Top Songs",
        "full-albums" => "Albums",
        "singles" => "Singles & EPs",
        "live-albums" => "Live Albums",
        "compilation-albums" => "Compilations",
        "appears-on-albums" => "Appears On",
        "music-videos" => "Music Videos",
        "playlists" => "Artist Playlists",
        "similar-artists" => "Similar Artists",
        _ => "See All",
    };
    let title = body
        .pointer("/attributes/title")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .unwrap_or(default_title)
        .to_owned();

    let mut pages = vec![body];
    for _ in 0..4 {
        let next_href = pages
            .last()
            .and_then(|b| b.get("next"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let Some(href) = next_href else {
            break;
        };
        let Ok(next_body) = crate::extended_endpoints::fetch_next_cursor(
            client,
            crate::client::AmpHost::Default,
            &href,
            lang,
        )
        .await
        else {
            break;
        };
        pages.push(next_body);
    }

    if section_id == "top-songs" {
        let mut tracks: Vec<TrackItem> = Vec::new();
        let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();
        for page in &pages {
            let mapper = ResourceMapper::from_response(page);
            for d in extract_data_identifiers(page) {
                let res = mapper
                    .resource(&d.id, &d.resource_type)
                    .or_else(|| {
                        page.get("data")
                            .and_then(Value::as_array)
                            .and_then(|arr| arr.iter().find(|v| v.get("id").and_then(Value::as_str) == Some(d.id.as_str())))
                    });
                if let Some(v) = res {
                    let tr = track_with_catalog_fallback(&mapper, v, (tracks.len() + 1) as u32);
                    if !tr.id.is_empty() && seen.insert(tr.id.clone()) {
                        tracks.push(tr);
                    }
                }
            }
        }
        return Ok(PageData {
            title,
            tracks,
            resource_id: artist_id.to_owned(),
            resource_kind: "artists".into(),
            ..Default::default()
        });
    }

    let wide = section_id == "music-videos";
    let mut items: Vec<LockupItem> = Vec::new();
    let mut seen: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    for page in &pages {
        let mapper = ResourceMapper::from_response(page);
        for d in extract_data_identifiers(page) {
            let res = mapper
                .resource(&d.id, &d.resource_type)
                .or_else(|| {
                    page.get("data")
                        .and_then(Value::as_array)
                        .and_then(|arr| arr.iter().find(|v| v.get("id").and_then(Value::as_str) == Some(d.id.as_str())))
                });
            if let Some(v) = res {
                let mut it = lockup_from_value(v);
                if wide {
                    it.aspect_ratio = "wide".into();
                }
                if !it.title.is_empty() && seen.insert((it.kind.clone(), it.id.clone())) {
                    items.push(it);
                }
            }
        }
    }

    Ok(PageData {
        title: title.clone(),
        shelves: vec![ShelfSection {
            id: format!("artist-see-all-{artist_id}-{section_id}"),
            title,
            kind: "grid".into(),
            items,
            hide_chevron: true,
            ..Default::default()
        }],
        resource_id: artist_id.to_owned(),
        resource_kind: "artists".into(),
        ..Default::default()
    })
}

pub async fn fetch_multiroom_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let body = crate::extended_endpoints::fetch_multiroom(client, sf, lang, id).await?;
    let mapper = ResourceMapper::from_response(&body);
    let mr = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"));
    let title = mr
        .map(|r| attr_str(r, "name"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Browse".into());
    let mut shelves = parse_grouping_shelves(&body);
    if shelves.is_empty() {
        if let Some(root) = mr {
            for child in mapper.related(root, "tabs") {
                let items: Vec<LockupItem> = mapper
                    .related(child, "contents")
                    .into_iter()
                    .map(lockup_from_value)
                    .filter(|l| !l.title.is_empty())
                    .collect();
                if !items.is_empty() {
                    shelves.push(ShelfSection {
                        id: child
                            .get("id")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_owned(),
                        title: attr_str(child, "name"),
                        kind: "lockup".into(),
                        items,
                        ..Default::default()
                    });
                }
            }
        }
    }
    Ok(PageData {
        title,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_charts_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    genre: Option<&str>,
) -> Result<PageData, ApiError> {
    let body = crate::extended_endpoints::fetch_charts(client, sf, lang, genre).await?;
    let mapper = ResourceMapper::from_response(&body);
    let mut shelves = Vec::new();
    if let Some(results) = body.get("results").and_then(Value::as_object) {
        for (group_key, charts_val) in results {
            if let Some(arr) = charts_val.as_array() {
                for chart in arr {
                    let chart_title = chart
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or(group_key)
                        .to_owned();
                    let data_arr = chart.get("data").and_then(Value::as_array);
                    let mut items = Vec::new();
                    if let Some(entries) = data_arr {
                        for entry in entries {
                            let resolved = entry
                                .get("id")
                                .and_then(Value::as_str)
                                .zip(entry.get("type").and_then(Value::as_str))
                                .and_then(|(id, t)| mapper.resource(id, t))
                                .unwrap_or(entry);
                            let l = lockup_from_value(resolved);
                            if !l.title.is_empty() {
                                items.push(l);
                            }
                        }
                    }
                    if !items.is_empty() {
                        shelves.push(ShelfSection {
                            id: format!("chart-{group_key}-{}", shelves.len()),
                            title: chart_title,
                            kind: "lockup".into(),
                            items,
                            ..Default::default()
                        });
                    }
                }
            }
        }
    }
    Ok(PageData {
        title: "Top Charts".into(),
        shelves,
        ..Default::default()
    })
}

fn concert_view_resources<'a>(
    mapper: &'a ResourceMapper,
    parent: &Value,
    view_key: &str,
) -> Vec<&'a Value> {
    let Some(arr) = parent
        .pointer(&format!("/views/{view_key}/data"))
        .and_then(Value::as_array)
    else {
        return Vec::new();
    };
    let mut out = Vec::with_capacity(arr.len());
    for entry in arr {
        let Some(id) = entry.get("id").and_then(Value::as_str) else {
            continue;
        };
        let rtype = entry
            .get("type")
            .and_then(Value::as_str)
            .unwrap_or("concerts");
        if let Some(res) = mapper.resource(id, rtype) {
            out.push(res);
        }
    }
    out
}

fn civil_from_unix_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m as u32, d as u32)
}

fn concert_date_filter_for_preset(preset: Option<&str>) -> Option<String> {
    let p = preset?.trim();
    if p.is_empty() || p == "all" {
        return None;
    }
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    let today_days = secs / 86_400;
    let dow = (today_days + 4).rem_euclid(7);
    let (start_d, end_d) = match p {
        "this-week" => (today_days, today_days + 7),
        "this-weekend" => {
            let days_to_fri = (5 - dow).rem_euclid(7);
            let fri = today_days + days_to_fri;
            (fri, fri + 2)
        }
        "this-month" => (today_days, today_days + 30),
        _ => return None,
    };
    let (y1, m1, d1) = civil_from_unix_days(start_d);
    let (y2, m2, d2) = civil_from_unix_days(end_d);
    Some(format!("{y1:04}-{m1:02}-{d1:02}..{y2:04}-{m2:02}-{d2:02}"))
}

fn format_concert_date_parts(iso: &str) -> (String, String, String) {
    let trimmed = iso.trim();
    if trimmed.len() < 10 {
        return (String::new(), String::new(), String::new());
    }
    let year = &trimmed[0..4];
    let month_num: u32 = trimmed[5..7].parse().unwrap_or(0);
    let day = trimmed[8..10].trim_start_matches('0');
    let day_str = if day.is_empty() { "1" } else { day };
    let month_abbr = match month_num {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "",
    };
    let month_nice = match month_num {
        1 => "Jan",
        2 => "Feb",
        3 => "Mar",
        4 => "Apr",
        5 => "May",
        6 => "Jun",
        7 => "Jul",
        8 => "Aug",
        9 => "Sep",
        10 => "Oct",
        11 => "Nov",
        12 => "Dec",
        _ => "",
    };
    let time_part = if trimmed.len() >= 16 && trimmed.as_bytes()[10] == b'T' {
        &trimmed[11..16]
    } else {
        ""
    };
    let readable = if !time_part.is_empty() {
        format!("{month_nice} {day_str}, {year} · {time_part}")
    } else {
        format!("{month_nice} {day_str}, {year}")
    };
    (month_abbr.to_owned(), day_str.to_owned(), readable)
}

fn venue_summary_from_concert(v: &Value, mapper: &ResourceMapper) -> (String, String) {
    let venue = mapper.related(v, "venues").into_iter().next();
    let Some(vn) = venue else {
        return (String::new(), String::new());
    };
    let vname = attr_str(vn, "name");
    let addr = vn
        .pointer("/attributes/structuredAddress/address")
        .and_then(Value::as_str)
        .unwrap_or("");
    let city = vn
        .pointer("/attributes/structuredAddress/city")
        .and_then(Value::as_str)
        .unwrap_or("");
    let region = vn
        .pointer("/attributes/structuredAddress/region")
        .and_then(Value::as_str)
        .unwrap_or("");
    let full_addr = match (!addr.is_empty(), !city.is_empty(), !region.is_empty()) {
        (true, true, true) => format!("{addr}, {city}, {region}"),
        (false, true, true) => format!("{city}, {region}"),
        (true, true, false) => format!("{addr}, {city}"),
        (false, true, false) => city.to_owned(),
        (true, false, _) => addr.to_owned(),
        _ => String::new(),
    };
    (vname, full_addr)
}

fn concert_lockup_from_value(v: &Value, mapper: &ResourceMapper) -> LockupItem {
    let id = v
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let artist = mapper.related(v, "artists").into_iter().next();
    let artist_name = artist.map(|a| attr_str(a, "name")).unwrap_or_default();
    let raw_name = attr_str(v, "name");
    let title = if !artist_name.is_empty() {
        artist_name.clone()
    } else if !raw_name.is_empty() {
        raw_name
    } else {
        "Upcoming Concert".to_owned()
    };
    let start_iso = attr_str(v, "startISODateTime");
    let (mon, day, readable_date) = format_concert_date_parts(&start_iso);
    let (venue_name, venue_addr) = venue_summary_from_concert(v, mapper);
    let venue_city = mapper
        .related(v, "venues")
        .into_iter()
        .next()
        .and_then(|vn| vn.pointer("/attributes/structuredAddress/city"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let city_or_addr = if !venue_city.is_empty() {
        venue_city
    } else {
        venue_addr.clone()
    };
    let subtitle = match (!venue_name.is_empty(), !readable_date.is_empty()) {
        (true, true) => format!("{venue_name} · {readable_date}"),
        (true, false) => venue_name.clone(),
        (false, true) => readable_date.clone(),
        (false, false) => venue_addr.clone(),
    };
    let artwork_url = artist
        .map(|a| artwork_from_value(a, 360))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| artwork_from_value(v, 360));
    let eyebrow = if !mon.is_empty() && !day.is_empty() {
        format!("{mon}|{day}")
    } else {
        String::new()
    };
    let route_path = if !id.is_empty() {
        format!("/concerts/{id}")
    } else {
        "/concerts".to_owned()
    };
    LockupItem {
        id,
        kind: "concerts".into(),
        title,
        subtitle,
        eyebrow,
        description: city_or_addr,
        artwork_url,
        route_path,
        share_url: attr_str(v, "url"),
        ..Default::default()
    }
}

fn parse_concerts_hub_containers(body: &Value) -> Vec<ShelfSection> {
    let mapper = ResourceMapper::from_response(body);
    let Some(containers_obj) = body
        .pointer("/results/containers")
        .and_then(Value::as_object)
    else {
        return Vec::new();
    };
    let default_order: Vec<String> = [
        "favorite-artists-concerts",
        "popular-concerts",
        "concerts-this-week",
        "concerts-next-week",
        "all-upcoming-concerts",
        "more-upcoming-concerts",
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();

    let order: Vec<String> = body
        .pointer("/results/meta/containers/order")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty())
        .unwrap_or(default_order);

    let mut shelves = Vec::new();
    for key in order {
        let Some(container) = containers_obj.get(&key) else {
            continue;
        };
        let sec_title = container
            .get("title")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .unwrap_or_else(|| match key.as_str() {
                "favorite-artists-concerts" => "Favorite Artists".into(),
                "popular-concerts" => "Popular Concerts".into(),
                "concerts-this-week" => "Concerts This Week".into(),
                "concerts-next-week" => "Concerts Next Week".into(),
                "all-upcoming-concerts" => "All Upcoming Concerts".into(),
                "more-upcoming-concerts" => "More Upcoming Concerts".into(),
                _ => "Concerts".into(),
            });
        let Some(data_arr) = container.get("data").and_then(Value::as_array) else {
            continue;
        };
        let mut items = Vec::with_capacity(data_arr.len());
        for entry in data_arr {
            let Some(cid) = entry.get("id").and_then(Value::as_str) else {
                continue;
            };
            let ctype = entry
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("concerts");
            if let Some(res) = mapper.resource(cid, ctype) {
                let l = concert_lockup_from_value(res, &mapper);
                if !l.title.is_empty() {
                    items.push(l);
                }
            }
        }
        if !items.is_empty() {
            let kind = if key == "favorite-artists-concerts" || key == "popular-concerts" {
                "lockup"
            } else {
                "concert_list"
            };
            shelves.push(ShelfSection {
                id: format!("concerts-{key}"),
                title: sec_title,
                kind: kind.into(),
                items,
                ..Default::default()
            });
        }
    }
    shelves
}

pub async fn fetch_concerts_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    geo_hash: Option<&str>,
    date_preset: Option<&str>,
) -> Result<PageData, ApiError> {
    let hub_id = if sf.is_empty() { "us" } else { sf };
    let clean_geo = geo_hash.map(str::trim).filter(|s| !s.is_empty());
    let date_filter = concert_date_filter_for_preset(date_preset);

    // Match Apple Music web Global Hub (`yce` / `kce`): when no location is selected
    // and no date filter is active, fetch popular concerts across global hub cities.
    if clean_geo.is_none() && date_filter.is_none() {
        let cities = [
            ("dr5r", "New York"),
            ("9q5c", "Los Angeles"),
            ("gcpv", "London"),
            ("xn76", "Tokyo"),
            ("u09t", "Paris"),
            ("r3gx", "Sydney"),
            ("u33d", "Berlin"),
            ("dpz8", "Toronto"),
        ];
        let mut shelves = Vec::new();
        for (gh, city_name) in cities {
            let opts = crate::extended_endpoints::ConcertsHubOptions {
                geo_hash: Some(gh),
                date_filter: None,
                genre_ids: &[],
            };
            if let Ok(body) = crate::extended_endpoints::fetch_concerts_hub_with_options(
                client,
                lang,
                hub_id,
                &["popular-concerts"],
                opts,
            )
            .await
            {
                let mapper = ResourceMapper::from_response(&body);
                if let Some(data_arr) = body
                    .pointer("/results/containers/popular-concerts/data")
                    .and_then(Value::as_array)
                {
                    let mut seen_artists = std::collections::HashSet::new();
                    let mut items = Vec::new();
                    for entry in data_arr {
                        let Some(cid) = entry.get("id").and_then(Value::as_str) else {
                            continue;
                        };
                        let ctype = entry
                            .get("type")
                            .and_then(Value::as_str)
                            .unwrap_or("concerts");
                        let Some(res) = mapper.resource(cid, ctype) else {
                            continue;
                        };
                        if let Some(aid) = res
                            .pointer("/relationships/artists/data/0/id")
                            .and_then(Value::as_str)
                        {
                            if !seen_artists.insert(aid.to_owned()) {
                                continue;
                            }
                        }
                        let l = concert_lockup_from_value(res, &mapper);
                        if !l.title.is_empty() {
                            items.push(l);
                        }
                    }
                    if !items.is_empty() {
                        shelves.push(ShelfSection {
                            id: format!("concerts-city-{gh}"),
                            title: format!("Popular in {city_name}"),
                            kind: "lockup".into(),
                            items,
                            ..Default::default()
                        });
                    }
                }
            }
        }
        shelves.sort_by(|a, b| b.items.len().cmp(&a.items.len()));
        return Ok(PageData {
            title: "Concerts".into(),
            concert_geo_hash: String::new(),
            concert_date_preset: "all".into(),
            shelves,
            ..Default::default()
        });
    }

    let containers = [
        "favorite-artists-concerts",
        "popular-concerts",
        "concerts-this-week",
        "concerts-next-week",
        "all-upcoming-concerts",
        "more-upcoming-concerts",
    ];
    let opts = crate::extended_endpoints::ConcertsHubOptions {
        geo_hash: clean_geo,
        date_filter: date_filter.as_deref(),
        genre_ids: &[],
    };
    let body = crate::extended_endpoints::fetch_concerts_hub_with_options(
        client,
        lang,
        hub_id,
        &containers,
        opts,
    )
    .await?;

    let mut shelves = parse_concerts_hub_containers(&body);
    if shelves.is_empty() {
        let mapper = ResourceMapper::from_response(&body);
        let items: Vec<LockupItem> = mapper
            .resources_for_type("concerts")
            .into_iter()
            .map(|c| concert_lockup_from_value(c, &mapper))
            .filter(|l| !l.title.is_empty())
            .collect();
        if !items.is_empty() {
            shelves.push(ShelfSection {
                id: "concerts-hub".into(),
                title: "Upcoming Concerts".into(),
                kind: "lockup".into(),
                items,
                ..Default::default()
            });
        }
    }

    Ok(PageData {
        title: "Concerts".into(),
        concert_geo_hash: clean_geo.unwrap_or("").to_owned(),
        concert_date_preset: date_preset.unwrap_or("all").to_owned(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_concert_detail_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let body = crate::extended_endpoints::fetch_concert_detail(client, sf, lang, id).await?;
    let mapper = ResourceMapper::from_response(&body);
    let concert = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| mapper.resources_for_type("concerts").into_iter().next())
        .or_else(|| body.pointer("/data/0"));

    let Some(c) = concert else {
        return Ok(PageData {
            title: "Concert".into(),
            resource_id: id.to_owned(),
            resource_kind: "concerts".into(),
            ..Default::default()
        });
    };

    let artists = mapper.related(c, "artists");
    let primary_artist = artists.first().copied();
    let artist_id = primary_artist
        .and_then(|a| a.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let artist_name = primary_artist
        .map(|a| attr_str(a, "name"))
        .unwrap_or_default();

    let raw_title = attr_str(c, "name");
    let title = if !raw_title.is_empty() {
        raw_title
    } else if !artist_name.is_empty() {
        artist_name.clone()
    } else {
        "Concert".to_owned()
    };

    let start_iso = attr_str(c, "startISODateTime");
    let timezone = attr_str(c, "timezone");
    let (_, _, readable_date) = format_concert_date_parts(&start_iso);
    let (venue_name, venue_addr) = venue_summary_from_concert(c, &mapper);

    let mut tickets_list: Vec<Value> = Vec::new();
    if let Some(arr) = c.pointer("/attributes/tickets").and_then(Value::as_array) {
        for t in arr {
            let url = t.get("url").and_then(Value::as_str).unwrap_or("");
            if url.is_empty() {
                continue;
            }
            let name = t
                .pointer("/dataProvider/name")
                .or_else(|| t.get("vendor"))
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("Get Tickets");
            tickets_list.push(serde_json::json!({
                "name": name,
                "url": url,
            }));
        }
    }
    let primary_ticket_url = tickets_list
        .first()
        .and_then(|t| t.get("url"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let ticket_provider = c
        .pointer("/attributes/eventDataProviders/0/name")
        .or_else(|| c.pointer("/attributes/ticketDataProvider/name"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();

    let artwork_url = {
        let own = artwork_from_value(c, 500);
        if !own.is_empty() {
            own
        } else {
            primary_artist
                .map(|a| artwork_from_value(a, 500))
                .unwrap_or_default()
        }
    };

    let mut shelves = Vec::new();

    let playlists: Vec<LockupItem> = mapper
        .related(c, "playlists")
        .into_iter()
        .map(lockup_from_value)
        .filter(|l| !l.title.is_empty())
        .collect();
    if !playlists.is_empty() {
        shelves.push(ShelfSection {
            id: "concert-setlist".into(),
            title: "Set List".into(),
            kind: "lockup".into(),
            items: playlists,
            ..Default::default()
        });
    }

    let artist_items: Vec<LockupItem> = artists
        .into_iter()
        .map(lockup_from_value)
        .filter(|l| !l.title.is_empty())
        .collect();
    if !artist_items.is_empty() {
        shelves.push(ShelfSection {
            id: "concert-artists".into(),
            title: "Artists".into(),
            kind: "circle_lockup".into(),
            items: artist_items,
            ..Default::default()
        });
    }

    let more_items: Vec<LockupItem> = concert_view_resources(&mapper, c, "more-upcoming-concerts")
        .into_iter()
        .map(|mc| concert_lockup_from_value(mc, &mapper))
        .filter(|l| !l.title.is_empty() && l.id != id)
        .collect();
    if !more_items.is_empty() {
        shelves.push(ShelfSection {
            id: "concert-more-upcoming".into(),
            title: "More Upcoming Concerts".into(),
            kind: "concert_list".into(),
            see_all_route: if !artist_id.is_empty() {
                format!("/concerts/artist/{artist_id}")
            } else {
                String::new()
            },
            items: more_items,
            ..Default::default()
        });
    }

    let share_url = {
        let u = attr_str(c, "url");
        if !u.is_empty() {
            u
        } else {
            format!("https://music.apple.com/{sf}/concerts/{id}")
        }
    };

    Ok(PageData {
        title,
        subtitle: artist_name,
        artist_id,
        artwork_url,
        release_date: readable_date,
        resource_id: id.to_owned(),
        resource_kind: "concerts".into(),
        share_url,
        concert_start_iso: start_iso,
        concert_timezone: timezone,
        concert_venue_name: venue_name,
        concert_venue_address: venue_addr,
        concert_ticket_url: primary_ticket_url,
        concert_ticket_provider: ticket_provider,
        concert_tickets_json: serde_json::to_string(&tickets_list)
            .unwrap_or_else(|_| "[]".into()),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_artist_concerts_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
    geo_hash: Option<&str>,
) -> Result<PageData, ApiError> {
    let body =
        crate::extended_endpoints::fetch_artist_concerts(client, sf, lang, id, geo_hash).await?;
    let mapper = ResourceMapper::from_response(&body);
    let artist = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| mapper.resources_for_type("artists").into_iter().next())
        .or_else(|| body.pointer("/data/0"));

    let artist_name = artist
        .map(|a| attr_str(a, "name"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Artist".to_owned());
    let artwork_url = artist
        .map(|a| artwork_from_value(a, 300))
        .unwrap_or_default();

    let mut shelves = Vec::new();
    if let Some(a) = artist {
        for (view_key, label) in [
            ("nearby-upcoming-concerts", "Nearby Upcoming Concerts"),
            ("all-upcoming-concerts", "All Upcoming Concerts"),
        ] {
            let items: Vec<LockupItem> = concert_view_resources(&mapper, a, view_key)
                .into_iter()
                .map(|c| concert_lockup_from_value(c, &mapper))
                .filter(|l| !l.title.is_empty())
                .collect();
            if !items.is_empty() {
                shelves.push(ShelfSection {
                    id: format!("artist-{view_key}"),
                    title: label.into(),
                    kind: "concert_list".into(),
                    items,
                    ..Default::default()
                });
            }
        }
    }

    Ok(PageData {
        title: format!("{artist_name} Concerts"),
        subtitle: artist_name,
        artist_id: id.to_owned(),
        artwork_url,
        resource_id: id.to_owned(),
        resource_kind: "artists".into(),
        share_url: format!("https://music.apple.com/{sf}/concerts/artist/{id}"),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_home_recommendations_voice(
    client: &AmpClient,
    lang: &str,
) -> Result<PageData, ApiError> {
    let tz = local_timezone_offset();
    let q = AmpQuery::new(lang)
        .with_timezone(tz)
        .param("name", "listen-now")
        .param("meta", "vacToken")
        .add_to_set(
            "displayFilter[kind]",
            &["MusicCardShelf", "MusicHorizontalLockupGrid"],
        )
        .add_to_set("types", &["albums", "playlists", "stations"])
        .add_to_set("with", &["marketingItems", "voice"])
        .add_to_set("extend", &["plainEditorialNotes"]);
    let body = client.get_json("/v1/me/recommendations", &q).await?;
    Ok(parse_recommendations_page(&body))
}

pub async fn fetch_library_songs_page(
    client: &AmpClient,
    lang: &str,
    sort: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<PageData, ApiError> {
    let mut q = AmpQuery::new(lang)
        .param("offset", offset.to_string())
        .param("limit", limit.max(1).to_string())
        .param("meta", "sorts")
        .param("include[library-songs]", "albums,artists,catalog");
    if let Some(s) = sort.filter(|s| !s.is_empty()) {
        q = q.param("sort", s);
    }
    let body = client.get_json("/v1/me/library/songs", &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let tracks: Vec<TrackItem> = extract_data_identifiers(&body)
        .into_iter()
        .enumerate()
        .filter_map(|(i, ident)| {
            let res = mapper.resource(&ident.id, &ident.resource_type)?;
            Some(track_with_catalog_fallback(
                &mapper,
                res,
                (offset + i + 1) as u32,
            ))
        })
        .collect();
    Ok(PageData {
        title: "Songs".into(),
        tracks,
        ..Default::default()
    })
}

pub async fn fetch_library_albums_page(
    client: &AmpClient,
    lang: &str,
    sort: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<PageData, ApiError> {
    let mut q = AmpQuery::new(lang)
        .param("offset", offset.to_string())
        .param("limit", limit.max(1).to_string())
        .param("includeOnly", "catalog,artists")
        .param("include[library-albums]", "catalog,artists")
        .param("include[albums]", "artists")
        .param("fields[artists]", "name,url")
        .param("fields[albums]", LIBRARY_ALBUM_FIELDS)
        .param("meta", "sorts");
    if let Some(s) = sort.filter(|s| !s.is_empty()) {
        q = q.param("sort", s);
    }
    let body = client.get_json("/v1/me/library/albums", &q).await?;
    let items = map_library_items(&body);
    let shelves = if items.is_empty() {
        Vec::new()
    } else {
        vec![ShelfSection {
            id: "library-albums".into(),
            title: "Albums".into(),
            kind: "lockup".into(),
            items,
            ..Default::default()
        }]
    };
    Ok(PageData {
        title: "Albums".into(),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_song_to_album_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    song_id: &str,
) -> Result<PageData, ApiError> {
    let q = AmpQuery::new(lang).param("limit", "1");
    if let Ok(body) = client
        .get_json(&format!("/v1/catalog/{sf}/songs/{song_id}/albums"), &q)
        .await
    {
        if let Some(album_id) = body
            .pointer("/data/0/id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            return fetch_album(client, sf, lang, album_id).await;
        }
    }
    let tracks = fetch_container_tracks(client, sf, lang, "songs", song_id).await?;
    let title = tracks
        .first()
        .map(|t| t.title.clone())
        .unwrap_or_else(|| "Song".into());
    Ok(PageData {
        title,
        tracks,
        resource_id: song_id.to_owned(),
        resource_kind: "songs".into(),
        ..Default::default()
    })
}

pub async fn fetch_social_profile_page(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    handle: &str,
) -> Result<PageData, ApiError> {
    let clean_handle = handle.trim().trim_start_matches('@');
    let mut is_owner = clean_handle.is_empty() || clean_handle.eq_ignore_ascii_case("me");
    let mut profile_id = if is_owner {
        "me".to_owned()
    } else {
        String::new()
    };
    let mut resolved_fallback: Option<Value> = None;

    if !is_owner {
        if let Ok(resolved) =
            crate::extended_endpoints::resolve_social_handle(client, lang, clean_handle).await
        {
            if let Some(me_res) = resolved.pointer("/resources/personal-social-profiles/me") {
                is_owner = true;
                profile_id = me_res
                    .get("id")
                    .and_then(Value::as_str)
                    .unwrap_or("me")
                    .to_owned();
            } else if let Some(pid) = resolved.pointer("/data/0/id").and_then(Value::as_str) {
                profile_id = pid.to_owned();
                if let Some(res) = resolved.pointer(&format!("/resources/social-profiles/{pid}")) {
                    if attr_str(res, "followState") == "self" {
                        is_owner = true;
                    }
                }
            }
            resolved_fallback = Some(resolved);
        } else if !clean_handle.is_empty() {
            profile_id = clean_handle.to_owned();
        }
    }

    let body = if is_owner {
        match crate::extended_endpoints::fetch_me_social_profile(client, lang, false).await {
            Ok(v) => v,
            Err(e) => match resolved_fallback.take() {
                Some(v) => v,
                None => return Err(e),
            },
        }
    } else if !profile_id.is_empty() {
        match crate::extended_endpoints::fetch_social_profiles(
            client,
            sf,
            lang,
            &[profile_id.as_str()],
        )
        .await
        {
            Ok(v) => v,
            Err(e) => match resolved_fallback.take() {
                Some(v) => v,
                None => return Err(e),
            },
        }
    } else {
        match resolved_fallback.take() {
            Some(v) => v,
            None => {
                crate::extended_endpoints::fetch_me_social_profile(client, lang, false).await?
            }
        }
    };

    let pmap = ResourceMapper::from_response(&body);
    let prof = extract_data_identifiers(&body)
        .first()
        .and_then(|d| pmap.resource(&d.id, &d.resource_type))
        .or_else(|| {
            pmap.resources_for_type("personal-social-profiles")
                .into_iter()
                .next()
        })
        .or_else(|| {
            pmap.resources_for_type("social-profiles")
                .into_iter()
                .next()
        })
        .or_else(|| body.pointer("/data/0"));

    let resolved_id = prof
        .and_then(|p| p.get("id"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .unwrap_or_else(|| profile_id.clone());

    let handle_out = prof
        .map(|p| attr_str(p, "handle"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if clean_handle.eq_ignore_ascii_case("me") {
                String::new()
            } else {
                clean_handle.to_owned()
            }
        });

    let title = prof
        .map(|p| attr_str(p, "name"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if !handle_out.is_empty() {
                format!("@{handle_out}")
            } else {
                "Profile".to_owned()
            }
        });

    let subtitle = if !handle_out.is_empty() {
        format!("@{handle_out}")
    } else {
        String::new()
    };

    let raw_follow_state = prof.map(|p| attr_str(p, "followState")).unwrap_or_default();
    let is_own_profile = is_owner || raw_follow_state == "self";
    let follow_state = if is_own_profile {
        "self".to_owned()
    } else if !raw_follow_state.is_empty() {
        raw_follow_state
    } else {
        "notFollowing".to_owned()
    };

    let is_private_profile = prof
        .and_then(|p| p.pointer("/attributes/isPrivate"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let is_verified_profile = prof
        .and_then(|p| p.pointer("/attributes/isVerified"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let hide_listening_to = prof
        .and_then(|p| p.pointer("/attributes/hideListeningTo"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let mut pending_followers_count = prof
        .and_then(|p| p.pointer("/attributes/pendingFollowersCount"))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32;

    let mut shelves = Vec::new();
    if let Some(p) = prof {
        if is_own_profile {
            let pending_items: Vec<LockupItem> = pmap
                .related(p, "pending-followers")
                .into_iter()
                .map(lockup_from_value)
                .filter(|l| !l.id.is_empty() && !l.title.is_empty())
                .collect();
            if !pending_items.is_empty() {
                if pending_followers_count == 0 {
                    pending_followers_count = pending_items.len() as u32;
                }
                shelves.push(ShelfSection {
                    id: "profile-pending-followers".into(),
                    title: "Follow Requests".into(),
                    kind: "pending_followers".into(),
                    items: pending_items,
                    ..Default::default()
                });
            }
        }

        for (rel, label, shelf_kind) in [
            ("shared-playlists", "Playlists", "lockup"),
            ("listening-to", "Listening To", "lockup"),
            ("followers", "Followers", "circle_lockup"),
            ("followees", "Following", "circle_lockup"),
        ] {
            let items: Vec<LockupItem> = pmap
                .related(p, rel)
                .into_iter()
                .map(lockup_from_value)
                .filter(|l| !l.title.is_empty())
                .collect();
            if !items.is_empty() {
                shelves.push(ShelfSection {
                    id: format!("profile-{rel}"),
                    title: label.into(),
                    kind: shelf_kind.into(),
                    items,
                    ..Default::default()
                });
            }
        }
    }

    let share_url = prof
        .map(|p| attr_str(p, "url"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| {
            if !handle_out.is_empty() {
                format!("https://music.apple.com/profile/{handle_out}")
            } else {
                String::new()
            }
        });

    let editorial_notes = if !is_own_profile && shelves.is_empty() && is_private_profile {
        "This is a private profile. Before you can see its contents, the owner has to approve your request to follow them.".to_owned()
    } else {
        String::new()
    };

    Ok(PageData {
        title,
        subtitle,
        artwork_url: prof.map(|p| artwork_from_value(p, 300)).unwrap_or_default(),
        editorial_notes,
        resource_id: resolved_id,
        resource_kind: "social-profiles".into(),
        share_url,
        is_favorited: follow_state == "following",
        follow_state,
        is_own_profile,
        is_private_profile,
        is_verified_profile,
        hide_listening_to,
        pending_followers_count,
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_social_profile_editor_data(
    client: &AmpClient,
    lang: &str,
) -> Result<Value, ApiError> {
    let body = crate::extended_endpoints::fetch_me_social_profile(client, lang, true).await?;
    let pmap = ResourceMapper::from_response(&body);
    let prof = extract_data_identifiers(&body)
        .first()
        .and_then(|d| pmap.resource(&d.id, &d.resource_type))
        .or_else(|| {
            pmap.resources_for_type("personal-social-profiles")
                .into_iter()
                .next()
        })
        .or_else(|| {
            pmap.resources_for_type("social-profiles")
                .into_iter()
                .next()
        })
        .or_else(|| body.pointer("/data/0"));

    let id = prof
        .and_then(|p| p.get("id"))
        .and_then(Value::as_str)
        .unwrap_or("me");
    let name = prof.map(|p| attr_str(p, "name")).unwrap_or_default();
    let handle = prof.map(|p| attr_str(p, "handle")).unwrap_or_default();
    let artwork_url = prof.map(|p| artwork_from_value(p, 240)).unwrap_or_default();
    let is_private = prof
        .and_then(|p| p.pointer("/attributes/isPrivate"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let hide_listening_to = prof
        .and_then(|p| p.pointer("/attributes/hideListeningTo"))
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let shareable_playlists: Vec<Value> = prof
        .map(|p| {
            pmap.related(p, "shareable-playlists")
                .into_iter()
                .filter_map(|pl| {
                    let pid = pl.get("id").and_then(Value::as_str)?;
                    let pname = attr_str(pl, "name");
                    if pid.is_empty() || pname.is_empty() {
                        return None;
                    }
                    let is_public = pl
                        .pointer("/attributes/isPublic")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let track_count = pl
                        .pointer("/attributes/trackCount")
                        .and_then(Value::as_u64)
                        .unwrap_or(0);
                    Some(serde_json::json!({
                        "id": pid,
                        "name": pname,
                        "artwork_url": artwork_from_value(pl, 120),
                        "is_public": is_public,
                        "track_count": track_count,
                    }))
                })
                .collect()
        })
        .unwrap_or_default();

    Ok(serde_json::json!({
        "loaded": true,
        "id": id,
        "name": name,
        "handle": handle,
        "artwork_url": artwork_url,
        "is_private": is_private,
        "hide_listening_to": hide_listening_to,
        "shareable_playlists": shareable_playlists,
    }))
}

pub async fn fetch_resolved_social_badging_map(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    force_refresh: bool,
) -> Result<Value, ApiError> {
    let resp =
        crate::extended_endpoints::fetch_social_badging_map(client, force_refresh).await?;
    let Some(raw_map) = resp
        .body
        .pointer("/results/badgingMap")
        .and_then(Value::as_object)
    else {
        return Ok(serde_json::json!({}));
    };

    let mut item_to_profile_ids: Vec<(String, Vec<String>)> = Vec::with_capacity(raw_map.len());
    let mut unique_profile_ids: std::collections::BTreeSet<String> =
        std::collections::BTreeSet::new();

    for (item_id, val) in raw_map {
        let mut pids: Vec<String> = Vec::new();
        if let Some(arr) = val.as_array() {
            for entry in arr {
                if let Some(s) = entry.as_str() {
                    if !s.is_empty() {
                        pids.push(s.to_owned());
                    }
                } else if let Some(s) = entry.get("id").and_then(Value::as_str) {
                    if !s.is_empty() {
                        pids.push(s.to_owned());
                    }
                }
            }
        } else if let Some(arr) = val.get("socialProfileIds").and_then(Value::as_array) {
            for entry in arr {
                if let Some(s) = entry.as_str() {
                    if !s.is_empty() {
                        pids.push(s.to_owned());
                    }
                }
            }
        }
        if !pids.is_empty() {
            for pid in &pids {
                unique_profile_ids.insert(pid.clone());
            }
            item_to_profile_ids.push((item_id.clone(), pids));
        }
    }

    if unique_profile_ids.is_empty() {
        return Ok(serde_json::json!({}));
    }

    let all_ids: Vec<String> = unique_profile_ids.into_iter().collect();
    let mut profile_lookup: HashMap<String, Value> = HashMap::new();
    for chunk in all_ids.chunks(100) {
        let refs: Vec<&str> = chunk.iter().map(String::as_str).collect();
        if let Ok(prof_body) =
            crate::extended_endpoints::fetch_social_profiles_light(client, sf, lang, &refs).await
        {
            let pmap = ResourceMapper::from_response(&prof_body);
            for prof in pmap.resources_for_type("social-profiles") {
                if let Some(pid) = prof.get("id").and_then(Value::as_str) {
                    let name = attr_str(prof, "name");
                    let handle = attr_str(prof, "handle");
                    let route_path = if !handle.is_empty() {
                        format!("/profile/{handle}")
                    } else {
                        format!("/profile/{pid}")
                    };
                    profile_lookup.insert(
                        pid.to_owned(),
                        serde_json::json!({
                            "id": pid,
                            "name": if !name.is_empty() { name } else { format!("@{handle}") },
                            "handle": handle,
                            "artwork_url": artwork_from_value(prof, 96),
                            "route_path": route_path,
                        }),
                    );
                }
            }
        }
    }

    let mut resolved = serde_json::Map::new();
    for (item_id, pids) in item_to_profile_ids {
        let friends: Vec<Value> = pids
            .into_iter()
            .filter_map(|pid| profile_lookup.get(&pid).cloned())
            .collect();
        if !friends.is_empty() {
            resolved.insert(item_id, Value::Array(friends));
        }
    }
    Ok(Value::Object(resolved))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_recommendations_maps_powerswoosh_reason_and_bg_color() {
        let raw = serde_json::json!({
            "data": [{ "id": "rec-1", "type": "personal-recommendation" }],
            "resources": {
                "personal-recommendation": {
                    "rec-1": {
                        "id": "rec-1",
                        "type": "personal-recommendation",
                        "attributes": {
                            "title": { "stringForDisplay": "Top Picks for You" },
                            "display": {
                                "kind": "MusicNotesHeroShelf",
                                "decorations": ["explanation"]
                            }
                        },
                        "relationships": {
                            "contents": {
                                "data": [{
                                    "id": "pl.u-1",
                                    "type": "playlists",
                                    "meta": {
                                        "reason": { "stringForDisplay": "Made for You" }
                                    }
                                }]
                            }
                        }
                    }
                },
                "playlists": {
                    "pl.u-1": {
                        "id": "pl.u-1",
                        "type": "playlists",
                        "attributes": {
                            "name": "Heavy Rotation Mix",
                            "artistNames": "Denny Caknan, Bernadya",
                            "artwork": {
                                "url": "https://is1-ssl.mzstatic.com/image/thumb/x/{w}x{h}bb.{f}",
                                "bgColor": "f5a623"
                            }
                        }
                    }
                }
            }
        });

        let page = parse_recommendations_page(&raw);
        assert_eq!(page.shelves.len(), 1);
        let s = &page.shelves[0];
        assert_eq!(s.kind, "powerswoosh");
        assert_eq!(s.title, "Top Picks for You");
        assert!(s.hide_chevron);
        assert_eq!(s.items[0].eyebrow, "Made for You");
        assert_eq!(s.items[0].subtitle, "Denny Caknan, Bernadya");
        assert_eq!(s.items[0].bg_color, "#f5a623");
        assert_eq!(s.items[0].aspect_ratio, "chin");
    }

    #[test]
    fn parse_recommendations_prefers_motion_tall_and_primary_content_header() {
        let raw = serde_json::json!({
            "data": [
                { "id": "rec-1", "type": "personal-recommendation" },
                { "id": "rec-2", "type": "personal-recommendation" }
            ],
            "resources": {
                "personal-recommendation": {
                    "rec-1": {
                        "id": "rec-1",
                        "type": "personal-recommendation",
                        "attributes": {
                            "title": { "stringForDisplay": "Top Picks for You" },
                            "display": { "kind": "MusicNotesHeroShelf", "decorations": ["explanation"] }
                        },
                        "relationships": {
                            "contents": {
                                "data": [{
                                    "id": "pl.pm-heavy",
                                    "type": "playlists",
                                    "meta": { "reason": { "stringForDisplay": "Made for You" } }
                                }]
                            }
                        }
                    },
                    "rec-2": {
                        "id": "rec-2",
                        "type": "personal-recommendation",
                        "attributes": {
                            "title": { "stringForDisplay": "More from Daft Punk" },
                            "display": { "kind": "MusicCoverShelf", "decorations": [] }
                        },
                        "relationships": {
                            "primary-content": { "data": [{ "id": "5468295", "type": "artists" }] },
                            "contents": { "data": [{ "id": "1440857781", "type": "albums" }] }
                        }
                    }
                },
                "playlists": {
                    "pl.pm-heavy": {
                        "id": "pl.pm-heavy",
                        "type": "playlists",
                        "attributes": {
                            "name": "Heavy Rotation",
                            "playlistType": "personal-mix",
                            "artistNames": "Bridgit Mendler, J-Rocks",
                            "editorialVideo": {
                                "motionTallVideo3x4": {
                                    "previewFrame": {
                                        "url": "https://is1-ssl.mzstatic.com/image/thumb/Video211/v4/x/{w}x{h}bb.{f}"
                                    }
                                }
                            },
                            "artwork": { "url": "https://is1-ssl.mzstatic.com/image/thumb/x/{w}x{h}cc.{f}", "bgColor": "cb6900" }
                        }
                    }
                },
                "artists": {
                    "5468295": {
                        "id": "5468295",
                        "type": "artists",
                        "attributes": {
                            "name": "Daft Punk",
                            "artwork": { "url": "https://is1-ssl.mzstatic.com/image/thumb/a/{w}x{h}ac.{f}" }
                        }
                    }
                },
                "albums": {
                    "1440857781": {
                        "id": "1440857781",
                        "type": "albums",
                        "attributes": {
                            "name": "Random Access Memories",
                            "artistName": "Daft Punk",
                            "artwork": { "url": "https://is1-ssl.mzstatic.com/image/thumb/b/{w}x{h}bb.{f}" }
                        }
                    }
                }
            }
        });

        let page = parse_recommendations_page(&raw);
        assert_eq!(page.shelves.len(), 2);
        assert_eq!(page.shelves[0].items[0].aspect_ratio, "tall");
        assert!(page.shelves[0].items[0].hide_title);
        assert!(
            page.shelves[0].items[0]
                .hero_artwork_url
                .contains("900x1200")
        );
        assert_eq!(page.shelves[1].header_eyebrow, "More From");
        assert_eq!(page.shelves[1].title, "Daft Punk");
        assert_eq!(page.shelves[1].header_artwork_kind, "artists");
        assert!(!page.shelves[1].hide_chevron);
    }

    #[test]
    fn parse_recommendations_preserves_sht_crop_in_super_hero_tall() {
        let raw = serde_json::json!({
            "data": [{
                "id": "rec-sht",
                "type": "personal-recommendation"
            }],
            "resources": {
                "personal-recommendation": {
                    "rec-sht": {
                        "id": "rec-sht",
                        "type": "personal-recommendation",
                        "attributes": {
                            "title": { "stringForDisplay": "Top Picks for You" },
                            "display": { "kind": "MusicNotesHeroShelf" }
                        },
                        "relationships": {
                            "contents": {
                                "data": [{ "id": "alb-1", "type": "albums" }]
                            }
                        }
                    }
                },
                "albums": {
                    "alb-1": {
                        "id": "alb-1",
                        "type": "albums",
                        "attributes": {
                            "name": "Test Album",
                            "artistName": "Test Artist",
                            "artwork": {
                                "url": "https://is1-ssl.mzstatic.com/image/thumb/Music20/v4/cover.jpg/{w}x{h}bb.{f}"
                            },
                            "editorialArtwork": {
                                "superHeroTall": {
                                    "url": "https://is1-ssl.mzstatic.com/image/thumb/Music20/v4/cover.jpg/{w}x{h}SHT.AMTPPS01.{f}?l=en-GB"
                                }
                            }
                        }
                    }
                }
            }
        });

        let page = parse_recommendations_page(&raw);
        assert_eq!(page.shelves[0].items[0].aspect_ratio, "tall");
        assert_eq!(
            page.shelves[0].items[0].hero_artwork_url,
            "https://is1-ssl.mzstatic.com/image/thumb/Music20/v4/cover.jpg/900x1200SHT.AMTPPS01.jpg?l=en-GB"
        );
    }

    #[test]
    fn parses_amp_singular_search_results_and_top_results_suggestions() {
        let raw_search = serde_json::json!({
            "results": {
                "top": {
                    "name": "Top Results",
                    "data": [{ "id": "159260351", "type": "artists" }]
                },
                "song": {
                    "name": "Songs",
                    "data": [{ "id": "1001", "type": "songs" }]
                },
                "album": {
                    "name": "Albums",
                    "data": [{ "id": "2001", "type": "albums" }]
                }
            },
            "resources": {
                "artists": {
                    "159260351": {
                        "id": "159260351",
                        "type": "artists",
                        "attributes": { "name": "Taylor Swift", "genreNames": ["Pop"] }
                    }
                },
                "songs": {
                    "1001": {
                        "id": "1001",
                        "type": "songs",
                        "attributes": {
                            "name": "Cruel Summer",
                            "artistName": "Taylor Swift",
                            "albumName": "Lover",
                            "durationInMillis": 178000
                        }
                    }
                },
                "albums": {
                    "2001": {
                        "id": "2001",
                        "type": "albums",
                        "attributes": { "name": "1989 (Taylor's Version)", "artistName": "Taylor Swift" }
                    }
                }
            }
        });
        let page = parse_search_results_page(&raw_search, "taylor swift");
        assert_eq!(page.shelves.len(), 3);
        assert_eq!(page.shelves[0].id, "search-top");
        assert_eq!(page.shelves[0].items[0].title, "Taylor Swift");
        assert_eq!(page.shelves[1].id, "search-songs");
        assert_eq!(page.shelves[1].tracks[0].title, "Cruel Summer");
        assert_eq!(page.shelves[2].id, "search-albums");
        assert_eq!(page.shelves[2].items[0].title, "1989 (Taylor's Version)");

        let raw_sug = serde_json::json!({
            "results": {
                "suggestions": [
                    { "kind": "terms", "displayTerm": "taylor swift", "searchTerm": "taylor swift" },
                    { "kind": "topResults", "content": { "id": "159260351", "type": "artists" } }
                ]
            },
            "resources": {
                "artists": {
                    "159260351": {
                        "id": "159260351",
                        "type": "artists",
                        "attributes": { "name": "Taylor Swift" }
                    }
                }
            }
        });
        let sugs = parse_search_suggestions_response(&raw_sug);
        assert_eq!(sugs, vec!["taylor swift"]);

        let raw_sug2 = serde_json::json!({
            "results": {
                "suggestions": [
                    { "kind": "terms", "displayTerm": "taylor", "searchTerm": "taylor" },
                    { "kind": "topResults", "content": { "id": "159260351", "type": "artists" } }
                ]
            },
            "resources": {
                "artists": {
                    "159260351": {
                        "id": "159260351",
                        "type": "artists",
                        "attributes": { "name": "Taylor Swift" }
                    }
                }
            }
        });
        let sugs2 = parse_search_suggestions_response(&raw_sug2);
        assert_eq!(sugs2, vec!["taylor", "Taylor Swift"]);
    }

    #[test]
    fn extracts_ttml_and_parses_lyrics_snippet() {
        let raw_lyr = serde_json::json!({
            "data": [{
                "id": "123",
                "type": "syllable-lyrics",
                "attributes": { "ttml": "<tt><body><div><p begin=\"1.0\" end=\"2.0\">Hi</p></div></body></tt>" }
            }]
        });
        assert!(
            extract_ttml_from_lyrics_response(&raw_lyr, "en-gb")
                .unwrap()
                .contains("Hi")
        );

        let raw_loc = serde_json::json!({
            "data": [{
                "id": "123",
                "type": "syllable-lyrics",
                "attributes": {
                    "ttml": "<tt><body><div><p begin=\"1.0\" end=\"2.0\">Hola</p></div></body></tt>",
                    "ttmlLocalizations": {
                        "en": "<tt><head><metadata><iTunesMetadata><translations><translation xml:lang=\"en\"><text for=\"L1\">Hello</text></translation></translations></iTunesMetadata></metadata></head><body><div><p begin=\"1.0\" end=\"2.0\" itunes:key=\"L1\">Hola</p></div></body></tt>"
                    }
                }
            }]
        });
        assert!(
            extract_ttml_from_lyrics_response(&raw_loc, "en-gb")
                .unwrap()
                .contains("<translations")
        );

        let raw_snip = serde_json::json!({
            "data": [{
                "id": "123",
                "type": "songs",
                "attributes": {
                    "name": "Cruel Summer",
                    "artistName": "Taylor Swift",
                    "albumName": "Lover",
                    "url": "https://music.apple.com/us/lyrics/123?ts=1000&te=5000",
                    "artwork": { "url": "https://is1-ssl.mzstatic.com/image/thumb/x/{w}x{h}bb.{f}" }
                }
            }],
            "meta": {
                "snippet": {
                    "lines": ["Fever dream high in the quiet of the night"]
                }
            }
        });
        let snip = parse_lyrics_snippet_response(&raw_snip, "123", 1000, 5000);
        assert_eq!(snip.song_name, "Cruel Summer");
        assert_eq!(snip.snippet_lines.len(), 1);
    }

    #[tokio::test]
    async fn lyrics_snippet_sends_platform_web_and_parses_results_shape() {
        let pke_body = serde_json::json!({
            "results": {
                "text": "Fever dream high\nQuiet of the night",
                "album": {
                    "attributes": {
                        "name": "Lover",
                        "artistName": "Taylor Swift",
                        "url": "https://music.apple.com/us/album/lover/1468058165",
                        "artwork": {
                            "url": "https://is1-ssl.mzstatic.com/image/thumb/x/{w}x{h}bb.{f}"
                        }
                    }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let captured_path = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let cap = captured_path.clone();
        let body_bytes = serde_json::to_vec(&pke_body).unwrap();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                if let Some(first_line) = req.lines().next() {
                    *cap.lock().unwrap() = first_line.to_owned();
                }
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let snip = fetch_lyrics_snippet(&client, "us", "en-us", "123", 1000, 5000, "tok")
            .await
            .unwrap();

        let req_line = captured_path.lock().unwrap().clone();
        assert!(
            req_line.contains("platform=web"),
            "expected platform=web in request line: {req_line}"
        );
        assert_eq!(
            snip.snippet_lines,
            vec!["Fever dream high", "Quiet of the night"]
        );
        assert!(
            snip.artwork_url.contains("600x600"),
            "expected artwork_url from results.album.attributes.artwork, got {:?}",
            snip.artwork_url
        );
        assert!(
            snip.share_url
                .contains("https://music.apple.com/us/album/lover/1468058165")
                && snip.share_url.contains("i=123"),
            "expected share_url from results.album.attributes.url with i=123, got {:?}",
            snip.share_url
        );
    }

    #[tokio::test]
    async fn library_detail_user_state_hydration_uses_active_storefront() {
        let lib_album_body = serde_json::json!({
            "data": [{
                "id": "l.1",
                "type": "library-albums",
                "attributes": { "name": "Test Album", "artistName": "Test Artist" },
                "relationships": {
                    "catalog": { "data": [{ "id": "1440857781", "type": "albums" }] },
                    "tracks": { "data": [{ "id": "i.1", "type": "library-songs" }] }
                }
            }],
            "resources": {
                "library-songs": {
                    "i.1": {
                        "id": "i.1",
                        "type": "library-songs",
                        "attributes": { "name": "Track 1", "artistName": "Test Artist", "playParams": { "id": "i.1", "catalogId": "1001", "kind": "song" } }
                    }
                },
                "albums": {
                    "1440857781": {
                        "id": "1440857781",
                        "type": "albums",
                        "attributes": { "name": "Test Album", "artistName": "Test Artist" }
                    }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let paths = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let paths_c = paths.clone();
        let lib_bytes = serde_json::to_vec(&lib_album_body).unwrap();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let paths_c = paths_c.clone();
                let lib_bytes = lib_bytes.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first = req.lines().next().unwrap_or("").to_owned();
                    paths_c.lock().unwrap().push(first.clone());
                    let body_bytes = if first.contains("/v1/me/library/albums/") {
                        lib_bytes
                    } else {
                        b"{}".to_vec()
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body_bytes.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.write_all(&body_bytes).await;
                });
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        client.set_user_token(Some("user-tok".into())).await;
        let _ = fetch_container_tracks(&client, "gb", "en-gb", "library-albums", "l.1")
            .await
            .unwrap();

        let captured = paths.lock().unwrap().clone();
        assert!(
            captured.iter().any(|p| p.contains("/v1/catalog/gb?")),
            "expected /v1/catalog/gb? user-state hydration, got {captured:?}"
        );
    }

    #[tokio::test]
    async fn fetch_album_hydrates_all_requested_views_and_params() {
        let album_body = serde_json::json!({
            "data": [{ "id": "alb-1", "type": "albums" }],
            "resources": {
                "albums": {
                    "alb-1": {
                        "id": "alb-1",
                        "type": "albums",
                        "attributes": { "name": "Album 1", "artistName": "Artist 1" },
                        "views": {
                            "more-by-artist": { "data": [{ "id": "alb-2", "type": "albums" }] },
                            "related-videos": { "data": [{ "id": "mv-1", "type": "music-videos" }] },
                            "audio-extras": { "data": [{ "id": "alb-3", "type": "albums" }] },
                            "video-extras": { "data": [{ "id": "mv-2", "type": "music-videos" }] }
                        }
                    },
                    "alb-2": { "id": "alb-2", "type": "albums", "attributes": { "name": "More Album", "artistName": "Artist 1" } },
                    "alb-3": { "id": "alb-3", "type": "albums", "attributes": { "name": "Audio Extra", "artistName": "Artist 1" } }
                },
                "music-videos": {
                    "mv-1": { "id": "mv-1", "type": "music-videos", "attributes": { "name": "Related Video", "artistName": "Artist 1" } },
                    "mv-2": { "id": "mv-2", "type": "music-videos", "attributes": { "name": "Video Extra", "artistName": "Artist 1" } }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let req_line = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let req_c = req_line.clone();
        let body_bytes = serde_json::to_vec(&album_body).unwrap();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                *req_c.lock().unwrap() = req.lines().next().unwrap_or("").to_owned();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let page = fetch_album(&client, "us", "en-us", "alb-1").await.unwrap();

        let shelf_ids: Vec<&str> = page.shelves.iter().map(|s| s.id.as_str()).collect();
        for expected in [
            "album-more-by-artist",
            "album-related-videos",
            "album-audio-extras",
            "album-video-extras",
        ] {
            assert!(
                shelf_ids.contains(&expected),
                "missing shelf {expected}, got {shelf_ids:?}"
            );
        }
        let line = req_line.lock().unwrap().clone();
        assert!(
            line.contains("include%5Bmusic-videos%5D=artists"),
            "missing include[music-videos]: {line}"
        );
        assert!(
            line.contains("fields%5Bartists%5D=name%2Curl"),
            "missing fields[artists]: {line}"
        );
        assert!(
            line.contains("fields%5Brecord-labels%5D=name%2Curl"),
            "missing fields[record-labels]: {line}"
        );
    }

    #[tokio::test]
    async fn fetch_library_search_hydrates_library_music_videos() {
        let search_body = serde_json::json!({
            "results": {
                "library-music-videos": {
                    "data": [{ "id": "i.mv1", "type": "library-music-videos" }]
                }
            },
            "resources": {
                "library-music-videos": {
                    "i.mv1": {
                        "id": "i.mv1",
                        "type": "library-music-videos",
                        "attributes": { "name": "My Library MV", "artistName": "Artist 1" }
                    }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let body_bytes = serde_json::to_vec(&search_body).unwrap();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = sock.read(&mut buf).await;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        client.set_user_token(Some("user-tok".into())).await;
        let page = fetch_library_search(&client, "en-us", "mv").await.unwrap();

        assert!(
            page.shelves
                .iter()
                .any(|s| s.id == "library-search-library-music-videos" && s.items.len() == 1),
            "expected library-search-library-music-videos shelf, got {:?}",
            page.shelves.iter().map(|s| &s.id).collect::<Vec<_>>()
        );
    }

    #[tokio::test]
    async fn fetch_song_credits_requests_credits_and_hydrates_relationship() {
        let credits_body = serde_json::json!({
            "data": [{ "id": "1001", "type": "songs" }],
            "resources": {
                "songs": {
                    "1001": {
                        "id": "1001",
                        "type": "songs",
                        "attributes": { "name": "Blinding Lights", "artistName": "The Weeknd" },
                        "relationships": {
                            "credits": { "data": [{ "id": "cr-1", "type": "credits" }] }
                        }
                    }
                },
                "credits": {
                    "cr-1": {
                        "id": "cr-1",
                        "type": "credits",
                        "attributes": {
                            "name": "Max Martin",
                            "roleNames": ["Producer"]
                        }
                    }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let req_line = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let req_c = req_line.clone();
        let body_bytes = serde_json::to_vec(&credits_body).unwrap();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                *req_c.lock().unwrap() = req.lines().next().unwrap_or("").to_owned();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let page = fetch_song_credits(&client, "us", "en-us", "1001")
            .await
            .unwrap();

        let line = req_line.lock().unwrap().clone();
        assert!(
            line.contains("credits"),
            "expected credits in include=: {line}"
        );
        assert!(
            line.contains("lyrics"),
            "expected lyrics in include=: {line}"
        );
        assert!(
            line.contains("music-videos"),
            "expected music-videos in include=: {line}"
        );
        assert!(
            page.editorial_notes.contains("Max Martin")
                && page.editorial_notes.contains("Producer"),
            "expected hydrated credits in editorial_notes, got {:?}",
            page.editorial_notes
        );
    }

    #[tokio::test]
    async fn fetch_song_credits_hydrates_credit_artists_categories() {
        let credits_body = serde_json::json!({
            "data": [{ "id": "1001", "type": "songs" }],
            "resources": {
                "songs": {
                    "1001": {
                        "id": "1001",
                        "type": "songs",
                        "attributes": { "name": "Blinding Lights", "artistName": "The Weeknd" },
                        "relationships": {
                            "credits": { "data": [{ "id": "cat-prod", "type": "credits" }] }
                        }
                    }
                },
                "credits": {
                    "cat-prod": {
                        "id": "cat-prod",
                        "type": "credits",
                        "attributes": { "kind": "production", "title": "PRODUCTION & ENGINEERING" },
                        "relationships": {
                            "credit-artists": { "data": [{ "id": "ca-1", "type": "credit-artists" }] }
                        }
                    }
                },
                "credit-artists": {
                    "ca-1": {
                        "id": "ca-1",
                        "type": "credit-artists",
                        "attributes": {
                            "name": "Max Martin",
                            "roleNames": ["Producer", "Programming"]
                        },
                        "relationships": {
                            "artists": { "data": [{ "id": "art-42", "type": "artists" }] }
                        }
                    }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let body_bytes = serde_json::to_vec(&credits_body).unwrap();
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = sock.read(&mut buf).await;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let page = fetch_song_credits(&client, "us", "en-us", "1001")
            .await
            .unwrap();
        let cat = page
            .shelves
            .iter()
            .find(|s| s.kind == "credit_category")
            .expect("expected credit_category shelf");
        assert_eq!(cat.title, "Production & Engineering");
        assert_eq!(cat.items[0].title, "Max Martin");
        assert_eq!(cat.items[0].subtitle, "Producer, Programming");
        assert_eq!(cat.items[0].route_path, "/artist/art-42");
    }

    #[tokio::test]
    async fn fetch_song_songwriters_extracts_credits_and_falls_back_to_composer_name() {
        let credits_body = serde_json::json!({
            "data": [{ "id": "1001", "type": "songs" }],
            "resources": {
                "songs": {
                    "1001": {
                        "id": "1001",
                        "type": "songs",
                        "attributes": { "name": "Blinding Lights", "composerName": "Fallback Writer" },
                        "relationships": {
                            "credits": { "data": [{ "id": "cat-comp", "type": "credits" }, { "id": "cat-prod", "type": "credits" }] }
                        }
                    }
                },
                "credits": {
                    "cat-comp": {
                        "id": "cat-comp",
                        "type": "credits",
                        "attributes": { "kind": "composition-and-lyrics", "title": "COMPOSITION & LYRICS" },
                        "relationships": {
                            "credit-artists": { "data": [{ "id": "ca-1", "type": "credit-artists" }, { "id": "ca-2", "type": "credit-artists" }] }
                        }
                    },
                    "cat-prod": {
                        "id": "cat-prod",
                        "type": "credits",
                        "attributes": { "kind": "production", "title": "PRODUCTION & ENGINEERING" },
                        "relationships": {
                            "credit-artists": { "data": [{ "id": "ca-3", "type": "credit-artists" }] }
                        }
                    }
                },
                "credit-artists": {
                    "ca-1": { "id": "ca-1", "type": "credit-artists", "attributes": { "name": "Abel Tesfaye", "roleNames": ["Composer", "Lyricist"] } },
                    "ca-2": { "id": "ca-2", "type": "credit-artists", "attributes": { "name": "Max Martin", "roleNames": ["Songwriter"] } },
                    "ca-3": { "id": "ca-3", "type": "credit-artists", "attributes": { "name": "Oscar Holter", "roleNames": ["Producer"] } }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let body_bytes = serde_json::to_vec(&credits_body).unwrap();
        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let _ = sock.read(&mut buf).await;
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let writers = fetch_song_songwriters(&client, "us", "en-us", "1001")
            .await
            .unwrap();
        assert_eq!(writers, vec!["Abel Tesfaye", "Max Martin"]);
    }

    #[test]
    fn parse_artist_prefers_video_preview_over_identity_hero_and_parses_key_color() {
        let sal_json = serde_json::json!({
            "data": [{
                "id": "1323414491",
                "type": "artists",
                "attributes": {
                    "name": "Sal Priadi",
                    "keyColor": "f4d8c5",
                    "artwork": { "url": "https://example.com/avatar/{w}x{h}bb.jpg", "bgColor": "111c20" },
                    "hero": [{ "content": [{ "artwork": {
                        "recommendedCropCodes": ["va", "vb", "vn"],
                        "url": "https://example.com/identity/{w}x{h}bb.jpg"
                    }}]}],
                    "editorialArtwork": {
                        "musicContentColorLogoTrimmed": {
                            "url": "https://example.com/logo/{w}x{h}bb.jpg",
                            "width": 3307,
                            "height": 696
                        }
                    },
                    "editorialVideo": {
                        "motionArtistFullscreen16x9": {
                            "previewFrame": { "url": "https://example.com/preview/{w}x{h}bb.jpg" },
                            "video": "https://mvod.itunes.apple.com/test.m3u8"
                        }
                    }
                }
            }]
        });
        let sal = parse_artist_response(&sal_json, "1323414491").unwrap();
        assert!(sal.hero_artwork_url.contains("preview/"));
        assert!(sal.hero_artwork_url.contains("sr.webp"));
        assert_eq!(sal.key_color, "#f4d8c5");
        assert!(sal.logo_artwork_url.ends_with("bb.webp"));

        let feast_json = serde_json::json!({
            "data": [{
                "id": "1241185143",
                "type": "artists",
                "attributes": {
                    "name": ".Feast",
                    "keyColor": "f02626",
                    "artwork": { "url": "https://example.com/avatar/{w}x{h}bb.jpg", "bgColor": "001e34" },
                    "hero": [{ "content": [{ "artwork": {
                        "recommendedCropCodes": ["va", "vb", "vf"],
                        "url": "https://example.com/feast-identity/{w}x{h}bb.jpg"
                    }}]}]
                }
            }]
        });
        let feast = parse_artist_response(&feast_json, "1241185143").unwrap();
        assert!(feast.hero_artwork_url.contains("feast-identity/"));
        assert!(feast.hero_artwork_url.contains("vf.webp"));
        assert_eq!(feast.key_color, "#f02626");
    }

    #[tokio::test]
    async fn fetch_curator_matches_rfe_params_and_kind_subtitle() {
        let curator_body = serde_json::json!({
            "data": [{ "id": "cur-1", "type": "apple-curators" }],
            "resources": {
                "apple-curators": {
                    "cur-1": {
                        "id": "cur-1",
                        "type": "apple-curators",
                        "attributes": {
                            "name": "The Zane Lowe Show",
                            "kind": "Show",
                            "url": "https://music.apple.com/us/curator/the-zane-lowe-show/cur-1"
                        }
                    }
                }
            }
        });
        let body_bytes = serde_json::to_vec(&curator_body).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let req_line = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let req_c = req_line.clone();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                *req_c.lock().unwrap() = req.lines().next().unwrap_or("").to_owned();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let page = fetch_curator(&client, "us", "en-us", "cur-1")
            .await
            .unwrap();

        let line = req_line.lock().unwrap().clone();
        assert!(
            line.contains("fields%5Balbums%5D=artistName%2CartistUrl%2Cartwork%2CcontentRating%2CeditorialArtwork%2Cname%2CplayParams%2CreleaseDate%2Curl"),
            "expected fields[albums] in request: {line}"
        );
        assert!(
            !line.contains("include%5Beditorial-elements%5D")
                && !line.contains("include%5Bsongs%5D")
                && !line.contains("omit%5Bresource%5D")
                && !line.contains("plainEditorialNotes"),
            "unexpected extra params in fetch_curator request: {line}"
        );
        assert!(
            line.contains("extend%5Bapple-curators%5D=playlistCount")
                && line.contains("extend%5Bcurators%5D=playlistCount"),
            "expected extend[*]=playlistCount in request: {line}"
        );
        assert_eq!(
            page.subtitle, "Show",
            "subtitle should reflect curator kind"
        );
    }

    #[tokio::test]
    async fn fetch_playlist_requests_and_hydrates_more_by_curator_and_featured_artists() {
        let playlist_body = serde_json::json!({
            "data": [{ "id": "pl.1", "type": "playlists" }],
            "resources": {
                "playlists": {
                    "pl.1": {
                        "id": "pl.1",
                        "type": "playlists",
                        "attributes": { "name": "Today's Hits", "curatorName": "Apple Music" },
                        "views": {
                            "featured-artists": {
                                "data": [{ "id": "art.1", "type": "artists" }]
                            },
                            "more-by-curator": {
                                "data": [{ "id": "pl.2", "type": "playlists" }]
                            }
                        }
                    },
                    "pl.2": {
                        "id": "pl.2",
                        "type": "playlists",
                        "attributes": { "name": "A-List Pop", "curatorName": "Apple Music" }
                    }
                },
                "artists": {
                    "art.1": {
                        "id": "art.1",
                        "type": "artists",
                        "attributes": { "name": "Artist One" }
                    }
                }
            }
        });
        let body_bytes = serde_json::to_vec(&playlist_body).unwrap();
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let req_line = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let req_c = req_line.clone();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]);
                *req_c.lock().unwrap() = req.lines().next().unwrap_or("").to_owned();
                let resp = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body_bytes.len()
                );
                let _ = sock.write_all(resp.as_bytes()).await;
                let _ = sock.write_all(&body_bytes).await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let page = fetch_playlist(&client, "us", "en-us", "pl.1")
            .await
            .unwrap();

        let line = req_line.lock().unwrap().clone();
        assert!(
            line.contains("views=featured-artists%2Cmore-by-curator"),
            "expected views=featured-artists,more-by-curator in request: {line}"
        );
        assert!(
            line.contains("limit%5Bview.more-by-curator%5D=15")
                && line.contains("limit%5Bview.featured-artists%5D=15"),
            "expected limit[view.*]=15 in request: {line}"
        );
        assert!(
            page.shelves
                .iter()
                .any(|s| s.id == "playlist-more-by-curator" && s.items.len() == 1),
            "expected hydrated more-by-curator shelf, got {:?}",
            page.shelves.iter().map(|s| &s.id).collect::<Vec<_>>()
        );
    }

    #[tokio::test]
    async fn fetch_grouping_and_by_id_send_fields_and_extend_without_editorial_video() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let reqs = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let reqs_c = reqs.clone();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let reqs_c = reqs_c.clone();
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    reqs_c
                        .lock()
                        .unwrap()
                        .push(req.lines().next().unwrap_or("").to_owned());
                    let _ = sock
                        .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                        .await;
                });
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        let _ = fetch_grouping_by_id(&client, "us", "en-us", "123")
            .await
            .unwrap();
        let _ = fetch_grouping(&client, "us", "en-us", "music")
            .await
            .unwrap();

        let captured = reqs.lock().unwrap().clone();
        assert_eq!(captured.len(), 2);
        let by_id = &captured[0];
        assert!(
            by_id.contains("fields%5Bartists%5D=name%2Curl%2Cartwork%2CeditorialArtwork%2CgenreNames%2CplainEditorialNotes"),
            "expected fields[artists] in fetch_grouping_by_id: {by_id}"
        );
        assert!(
            by_id.contains("fields%5Balbums%5D=name%2Curl%2Cartwork%2CeditorialArtwork%2CgenreNames%2CartistName%2CtrackCount%2CcontentRating%2CplainEditorialNotes"),
            "expected fields[albums] in fetch_grouping_by_id: {by_id}"
        );
        assert!(
            by_id.contains("extend=artistUrl%2CeditorialArtwork%2CplainEditorialNotes")
                && !by_id.contains("editorialVideo"),
            "expected extend=artistUrl,editorialArtwork,plainEditorialNotes without editorialVideo in fetch_grouping_by_id: {by_id}"
        );

        let by_name = &captured[1];
        assert!(
            by_name.contains("extend=artistUrl%2CeditorialArtwork%2CplainEditorialNotes&")
                && by_name.contains("extend%5Bstation-events%5D=editorialVideo"),
            "expected extend=artistUrl,editorialArtwork,plainEditorialNotes (and extend[station-events]=editorialVideo) in fetch_grouping: {by_name}"
        );
    }

    #[tokio::test]
    async fn fetch_station_next_tracks_omits_include_songs_and_body() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let captured = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let captured_c = captured.clone();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            if let Ok((mut sock, _)) = listener.accept().await {
                let mut buf = [0u8; 4096];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                *captured_c.lock().unwrap() = String::from_utf8_lossy(&buf[..n]).into_owned();
                let _ = sock
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                    .await;
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        client.set_user_token(Some("user-tok".into())).await;
        let _ = fetch_station_next_tracks(&client, "en-us", "ra.1")
            .await
            .unwrap();

        let raw = captured.lock().unwrap().clone();
        let first_line = raw.lines().next().unwrap_or("");
        assert!(
            !first_line.contains("include%5Bsongs%5D"),
            "unexpected include[songs] in request: {first_line}"
        );
        let body = raw.split("\r\n\r\n").nth(1).unwrap_or("");
        assert!(body.is_empty(), "expected empty POST body, got {body:?}");
    }

    #[tokio::test]
    async fn fetch_container_tracks_non_live_station_uses_next_tracks_without_live_fallback() {
        let station_meta = serde_json::json!({
            "data": [{
                "id": "ra.q-MNDEBw",
                "type": "stations",
                "attributes": { "name": "Heartbreak", "isLive": false }
            }]
        });
        let next_tracks_body = serde_json::json!({
            "data": [{ "id": "1001", "type": "songs" }],
            "resources": {
                "songs": {
                    "1001": {
                        "id": "1001",
                        "type": "songs",
                        "attributes": { "name": "Song 1", "artistName": "Artist 1", "albumName": "Album 1" }
                    }
                }
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let next_req = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let next_req_c = next_req.clone();

        tokio::spawn(async move {
            use tokio::io::{AsyncReadExt, AsyncWriteExt};
            loop {
                let Ok((mut sock, _)) = listener.accept().await else {
                    break;
                };
                let next_req_c = next_req_c.clone();
                let sm = serde_json::to_vec(&station_meta).unwrap();
                let nt = serde_json::to_vec(&next_tracks_body).unwrap();
                tokio::spawn(async move {
                    let mut buf = [0u8; 4096];
                    let n = sock.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first = req.lines().next().unwrap_or("");
                    let body = if first.contains("/v1/me/stations/next-tracks/") {
                        *next_req_c.lock().unwrap() = req.into_owned();
                        nt
                    } else {
                        sm
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                    let _ = sock.write_all(&body).await;
                });
            }
        });

        let client = crate::client::AmpClient::with_base_url(format!("http://{addr}")).unwrap();
        client.set_developer_token(Some("dev-tok".into())).await;
        client.set_user_token(Some("user-tok".into())).await;
        let tracks = fetch_container_tracks(&client, "id", "en-gb", "stations", "ra.q-MNDEBw")
            .await
            .unwrap();
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].kind, "songs");
        assert_ne!(tracks[0].album_name, "Live Radio");
        let req_str = next_req.lock().unwrap().clone();
        assert!(!req_str.contains("include%5Bsongs%5D"));
    }
}

pub async fn fetch_song_credits(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    id: &str,
) -> Result<PageData, ApiError> {
    let is_lib = id.starts_with("i.");
    let path = if is_lib {
        format!("/v1/me/library/songs/{id}")
    } else {
        format!("/v1/catalog/{sf}/songs/{id}")
    };
    let mut q = AmpQuery::new(lang);
    if is_lib {
        q = q.param("include", "catalog,artists,albums");
    } else {
        q = q
            .param("include", "albums,artists,credits,lyrics,music-videos")
            .param("fields[artists]", "name,url")
            .param("fields[albums]", "artistName,artistUrl,artwork,name,url")
            .add_to_set(
                "extend",
                &["editorialArtwork", "audioTraits", "lyricsExcerpt", "offers"],
            );
    }
    let body = client.get_json(&path, &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let song = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(path.clone()))?;

    let cat_song = if is_lib {
        mapper.related(song, "catalog").into_iter().next()
    } else {
        None
    };
    let src = cat_song.unwrap_or(song);

    let title = attr_str(src, "name");
    let artist_name = attr_str(src, "artistName");
    let album_name = attr_str(src, "albumName");
    let composer = attr_str(src, "composerName");
    let isrc = attr_str(src, "isrc");
    let release_date = attr_str(src, "releaseDate");
    let genre = src
        .pointer("/attributes/genreNames/0")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let traits: Vec<String> = src
        .pointer("/attributes/audioTraits")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(|t| match t {
                    "lossless" => "Lossless",
                    "hi-res-lossless" => "Hi-Res Lossless",
                    "atmos" => "Dolby Atmos",
                    "spatial" => "Spatial Audio",
                    "lossy-stereo" => "AAC",
                    other => other,
                })
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();

    let mut lines = Vec::new();
    let mut shelves = Vec::new();
    let mut credit_category_shelves = Vec::new();
    let mut has_performing_artists_cat = false;

    for (cat_idx, credit) in mapper.related(src, "credits").into_iter().enumerate() {
        let credit_artists = mapper.related(credit, "credit-artists");
        if !credit_artists.is_empty() {
            let raw_title = attr_str(credit, "title");
            let cat_title = if raw_title.is_empty() {
                "Credits".to_owned()
            } else {
                raw_title
                    .split_whitespace()
                    .map(|w| {
                        let mut ch = w.chars();
                        match ch.next() {
                            Some(first) => {
                                format!("{}{}", first.to_uppercase(), ch.as_str().to_lowercase())
                            }
                            None => String::new(),
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ")
            };
            let cat_kind = attr_str(credit, "kind");
            if cat_title.eq_ignore_ascii_case("Performing Artists") {
                has_performing_artists_cat = true;
            }
            let mut cat_items = Vec::new();
            let mut summary = Vec::new();
            for ca in credit_artists {
                let name = attr_str(ca, "name");
                if name.is_empty() {
                    continue;
                }
                let roles = ca
                    .pointer("/attributes/roleNames")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter()
                            .filter_map(Value::as_str)
                            .collect::<Vec<_>>()
                            .join(", ")
                    })
                    .unwrap_or_default();
                let linked_artist_id = ca
                    .pointer("/relationships/artists/data/0/id")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned();
                let route_path = if !linked_artist_id.is_empty() {
                    format!("/artist/{linked_artist_id}")
                } else {
                    String::new()
                };
                summary.push(if roles.is_empty() {
                    name.clone()
                } else {
                    format!("{name} ({roles})")
                });
                cat_items.push(LockupItem {
                    id: ca
                        .get("id")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_owned(),
                    kind: "credit-artists".into(),
                    title: name,
                    subtitle: roles,
                    artwork_url: artwork_from_value(ca, 160),
                    route_path,
                    aspect_ratio: "square".into(),
                    ..Default::default()
                });
            }
            if !cat_items.is_empty() {
                lines.push(format!("{cat_title}\n{}", summary.join("\n")));
                credit_category_shelves.push(ShelfSection {
                    id: format!("credits-cat-{cat_kind}-{cat_idx}"),
                    title: cat_title,
                    kind: "credit_category".into(),
                    items: cat_items,
                    ..Default::default()
                });
            }
            continue;
        }

        let name = attr_str(credit, "name");
        let name = if name.is_empty() {
            attr_str(credit, "artistName")
        } else {
            name
        };
        if name.is_empty() {
            continue;
        }
        let roles = credit
            .pointer("/attributes/roleNames")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| attr_str(credit, "role"));
        let header = if roles.is_empty() {
            "Credits".to_owned()
        } else {
            roles
        };
        lines.push(format!("{header}\n{name}"));
    }

    if !has_performing_artists_cat && !artist_name.is_empty() {
        lines.insert(0, format!("Performing Artists\n{artist_name}"));
    }
    if credit_category_shelves.is_empty() && !composer.is_empty() {
        lines.push(format!("Composition & Lyrics\n{composer}"));
    }
    if let Some(excerpt) = src
        .pointer("/attributes/lyricsExcerpt/text")
        .or_else(|| src.pointer("/attributes/lyricsExcerpt"))
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
    {
        lines.push(format!("Lyrics\n{}", excerpt.trim()));
    }
    if !album_name.is_empty() {
        lines.push(format!("Album\n{album_name}"));
    }
    if !traits.is_empty() {
        lines.push(format!("Available Audio Quality\n{}", traits.join(" · ")));
    }
    if !isrc.is_empty() {
        lines.push(format!("ISRC\n{isrc}"));
    }

    let artist_id = mapper
        .related(src, "artists")
        .into_iter()
        .next()
        .and_then(|a| a.get("id").and_then(Value::as_str))
        .unwrap_or("")
        .to_owned();

    shelves.extend(credit_category_shelves);
    if !has_performing_artists_cat {
        let artist_items: Vec<LockupItem> = mapper
            .related(src, "artists")
            .into_iter()
            .map(lockup_from_value)
            .filter(|l| !l.title.is_empty())
            .collect();
        if !artist_items.is_empty() {
            shelves.push(ShelfSection {
                id: format!("credits-artists-{id}"),
                title: "Performing Artists".into(),
                kind: "circle_lockup".into(),
                items: artist_items,
                ..Default::default()
            });
        }
    }
    let mv_items: Vec<LockupItem> = mapper
        .related(src, "music-videos")
        .into_iter()
        .map(lockup_from_value)
        .filter(|l| !l.title.is_empty())
        .collect();
    if !mv_items.is_empty() {
        shelves.push(ShelfSection {
            id: format!("credits-mv-{id}"),
            title: "Music Videos".into(),
            kind: "lockup".into(),
            items: mv_items,
            ..Default::default()
        });
    }
    let album_items: Vec<LockupItem> = mapper
        .related(src, "albums")
        .into_iter()
        .map(lockup_from_value)
        .filter(|l| !l.title.is_empty())
        .collect();
    if !album_items.is_empty() {
        shelves.push(ShelfSection {
            id: format!("credits-album-{id}"),
            title: "Appears On".into(),
            kind: "lockup".into(),
            items: album_items,
            ..Default::default()
        });
    }

    let (bg_color, is_dark_ambient) = bg_color_and_dark(src);
    Ok(PageData {
        title: if title.is_empty() {
            "Credits".into()
        } else {
            title
        },
        subtitle: artist_name,
        artist_id,
        artwork_url: detail_static_artwork(src, 600),
        bg_color,
        is_dark_ambient,
        editorial_notes: lines.join(
            "

",
        ),
        genre,
        release_date,
        resource_id: id.to_owned(),
        resource_kind: if is_lib {
            "library-songs".into()
        } else {
            "songs".into()
        },
        share_url: attr_str(src, "url"),
        shelves,
        ..Default::default()
    })
}

pub async fn fetch_song_songwriters(
    client: &AmpClient,
    sf: &str,
    lang: &str,
    song_id: &str,
) -> Result<Vec<String>, ApiError> {
    let mut catalog_id = song_id.trim().to_owned();
    if catalog_id.is_empty() {
        return Ok(Vec::new());
    }
    if catalog_id.starts_with("i.") {
        let q = AmpQuery::new(lang).param("include", "catalog");
        if let Ok(lib_body) = client
            .get_json(&format!("/v1/me/library/songs/{catalog_id}"), &q)
            .await
        {
            if let Some(cid) = lib_body
                .pointer("/data/0/relationships/catalog/data/0/id")
                .and_then(Value::as_str)
                .map(str::to_owned)
                .or_else(|| {
                    ResourceMapper::from_response(&lib_body)
                        .resources_for_type("songs")
                        .first()
                        .and_then(|s| s.get("id").and_then(Value::as_str))
                        .map(str::to_owned)
                })
            {
                catalog_id = cid;
            }
        }
    }

    let q = AmpQuery::new(lang).param("include", "credits");
    let path = format!("/v1/catalog/{sf}/songs/{catalog_id}");
    let body = client.get_json(&path, &q).await?;
    let mapper = ResourceMapper::from_response(&body);
    let src = extract_data_identifiers(&body)
        .first()
        .and_then(|d| mapper.resource(&d.id, &d.resource_type))
        .or_else(|| body.pointer("/data/0"))
        .ok_or_else(|| ApiError::EmptyBody(path))?;

    let mut writers: Vec<String> = Vec::new();
    fn push_unique(writers: &mut Vec<String>, name: &str) {
        let trimmed = name.trim();
        if !trimmed.is_empty() && !writers.iter().any(|w| w.eq_ignore_ascii_case(trimmed)) {
            writers.push(trimmed.to_owned());
        }
    }

    for credit in mapper.related(src, "credits") {
        let cat_title = attr_str(credit, "title").to_ascii_lowercase();
        let cat_kind = attr_str(credit, "kind").to_ascii_lowercase();
        let is_writing_cat = cat_kind.contains("composition")
            || cat_kind.contains("writing")
            || cat_kind.contains("songwriter")
            || cat_title.contains("composition")
            || cat_title.contains("lyrics")
            || cat_title.contains("songwriter")
            || cat_title.contains("writing");

        let credit_artists = mapper.related(credit, "credit-artists");
        if !credit_artists.is_empty() {
            for ca in credit_artists {
                let name = attr_str(ca, "name");
                let has_writing_role = ca
                    .pointer("/attributes/roleNames")
                    .and_then(Value::as_array)
                    .map(|arr| {
                        arr.iter().filter_map(Value::as_str).any(|r| {
                            let rl = r.to_ascii_lowercase();
                            rl.contains("composer")
                                || rl.contains("lyricist")
                                || rl.contains("songwriter")
                                || rl.contains("writer")
                        })
                    })
                    .unwrap_or(false);
                if is_writing_cat || has_writing_role {
                    push_unique(&mut writers, &name);
                }
            }
        } else {
            let name = attr_str(credit, "name");
            let has_writing_role = credit
                .pointer("/attributes/roleNames")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter().filter_map(Value::as_str).any(|r| {
                        let rl = r.to_ascii_lowercase();
                        rl.contains("composer")
                            || rl.contains("lyricist")
                            || rl.contains("songwriter")
                            || rl.contains("writer")
                    })
                })
                .unwrap_or(false);
            if is_writing_cat || has_writing_role {
                push_unique(&mut writers, &name);
            }
        }
    }

    if writers.is_empty() {
        let composer = attr_str(src, "composerName");
        if !composer.is_empty() {
            for part in composer.split(&[',', '&'][..]) {
                push_unique(&mut writers, part);
            }
        }
    }

    Ok(writers)
}

#[cfg(test)]
mod audio_analysis_tests {
    use super::*;
    use serde_json::json;

    fn sample_apple_analysis_json() -> Value {
        json!({
            "data": [{
                "id": "1868294171",
                "type": "audio-analysis",
                "href": "/v1/catalog/id/audio-analysis/1868294171",
                "attributes": {
                    "acousticness": { "beginning": 0.95, "ending": 0.86, "main": 0.98 },
                    "beats": {
                        "barsInMilliseconds": [
                            688, 2918, 5137, 240697, 242919, 245166, 247438, 249695
                        ],
                        "beatsInMilliseconds": [140, 688, 1236, 249141, 249695]
                    },
                    "bpm": { "beginning": 108, "ending": 107, "main": 107, "percentDeviation": 0 },
                    "danceability": { "beginning": 0.71, "ending": 0.46, "main": 0.45 },
                    "energy": { "beginning": 0.48, "ending": 0.57, "main": 0.41 },
                    "key": {
                        "beginning": { "mode": "minor", "tonic": "C#" },
                        "ending": { "mode": "major", "tonic": "G" },
                        "main": { "mode": "major", "tonic": "G" }
                    },
                    "loudness": {
                        "beginning": { "peak": 0.0319, "range": 1.629, "value": -8.8027 },
                        "ending": { "peak": 0.0818, "range": 5.180, "value": -5.9052 },
                        "main": { "peak": 0.0991, "range": 4.355, "value": -7.1161 }
                    },
                    "melodicness": { "beginning": 0.91, "ending": 0.77, "main": 0.94 },
                    "valence": { "beginning": 0.84, "ending": 0.72, "main": 0.83 },
                    "vocalActivity": [
                        { "startInMilliseconds": 0, "endInMilliseconds": 4300, "strength": "very-high" },
                        { "startInMilliseconds": 235600, "endInMilliseconds": 240400, "strength": "very-high" },
                        { "startInMilliseconds": 240600, "endInMilliseconds": 241800, "strength": "low" },
                        { "startInMilliseconds": 242000, "endInMilliseconds": 242700, "strength": "very-low" }
                    ]
                }
            }]
        })
    }

    #[test]
    fn parses_real_apple_audio_analysis_schema() {
        let parsed = parse_audio_analysis_response(&sample_apple_analysis_json(), "1868294171");
        assert_eq!(parsed.song_id, "1868294171");
        assert_eq!(parsed.bpm.beginning, Some(108.0));
        assert_eq!(parsed.bpm.ending, Some(107.0));
        assert_eq!(parsed.tempo_bpm, Some(107.0));
        assert!((parsed.loudness_db.unwrap() - (-7.1161)).abs() < 1e-4);
        assert_eq!(parsed.key.ending.as_ref().unwrap().tonic, "G");
        assert_eq!(parsed.key.ending.as_ref().unwrap().mode, "major");
        assert_eq!(parsed.beats.bars_ms.last(), Some(&249695));
        assert_eq!(parsed.vocal_activity.len(), 4);
        assert_eq!(parsed.last_prominent_vocal_end_ms(252_000), Some(241_800));
        assert_eq!(parsed.first_prominent_vocal_start_ms(), Some(0));
    }

    #[test]
    fn bar_aligned_compatible_transition_avoids_vocals() {
        let cur = parse_audio_analysis_response(&sample_apple_analysis_json(), "1868294171");
        let next = AudioAnalysisPayload {
            song_id: "next_ok".into(),
            bpm: AudioBpm {
                beginning: Some(108.0),
                ending: Some(108.0),
                main: Some(108.0),
                percent_deviation: Some(0.0),
            },
            key: AudioKey {
                beginning: Some(MusicalKey {
                    tonic: "D".into(),
                    mode: "major".into(),
                }),
                ending: None,
                main: None,
            },
            energy: SectionMetric {
                beginning: Some(0.55),
                ending: Some(0.55),
                main: Some(0.55),
            },
            loudness: AudioLoudness {
                beginning: LoudnessSection {
                    value: Some(-6.5),
                    peak: Some(0.08),
                    range: Some(3.0),
                },
                ending: LoudnessSection::default(),
                main: LoudnessSection {
                    value: Some(-6.5),
                    peak: Some(0.09),
                    range: Some(3.0),
                },
            },
            vocal_activity: vec![VocalActivitySpan {
                start_ms: 9000,
                end_ms: 25000,
                strength: VocalStrength::VeryHigh,
            }],
            ..Default::default()
        };

        let plan = cur.compute_automatic_crossfade_plan(252_000, Some(&next));
        assert!(plan.duration_ms >= 2000 && plan.duration_ms <= 8500);
        let start = plan.start_at_ms.expect("should compute start_at_ms");
        assert!(start >= 241_800, "must not clash with outgoing vocals (got {start})");
        assert_eq!(plan.curve, CrossfadeCurveHint::EqualPower);
        assert!(plan.out_curve_exp >= 0.65 && plan.out_curve_exp <= 1.75);
        assert!(plan.in_curve_exp >= 0.62 && plan.in_curve_exp <= 1.70);
        assert!(plan.in_fade_ratio > 0.0 && plan.in_fade_ratio <= 1.0);
        assert!(plan.bass_swap > 0.0 && plan.bass_swap <= 1.0);
    }

    #[test]
    fn clashing_key_tempo_and_immediate_vocals_uses_short_smooth_dip() {
        let cur = parse_audio_analysis_response(&sample_apple_analysis_json(), "1868294171");
        let next = AudioAnalysisPayload {
            song_id: "next_clash".into(),
            bpm: AudioBpm {
                beginning: Some(148.0),
                ending: Some(148.0),
                main: Some(148.0),
                percent_deviation: Some(0.0),
            },
            key: AudioKey {
                beginning: Some(MusicalKey {
                    tonic: "G#".into(),
                    mode: "major".into(),
                }),
                ending: None,
                main: None,
            },
            energy: SectionMetric {
                beginning: Some(0.92),
                ending: Some(0.92),
                main: Some(0.92),
            },
            loudness: AudioLoudness {
                beginning: LoudnessSection {
                    value: Some(-5.5),
                    peak: Some(0.09),
                    range: Some(2.0),
                },
                ending: LoudnessSection::default(),
                main: LoudnessSection {
                    value: Some(-5.5),
                    peak: Some(0.09),
                    range: Some(2.0),
                },
            },
            vocal_activity: vec![VocalActivitySpan {
                start_ms: 0,
                end_ms: 5000,
                strength: VocalStrength::VeryHigh,
            }],
            ..Default::default()
        };

        let plan = cur.compute_automatic_crossfade_plan(252_000, Some(&next));
        assert_eq!(plan.duration_ms, 0);
    }
}
