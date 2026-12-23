use super::dmap;
use super::session::DaapSession;
use crate::client::AppleStoreError;
use crate::cloud_bag::resolve_cloud_bag_urls;
use crate::ffi::{aauth_client, aauth_store_session};

const DAAP_ITEMS_META: &str = "dmap.itemid,dmap.itemavailable,dmap.itemname,dmap.itemkind,dmap.itemdateadded,daap.songartist,daap.songalbum,daap.songalbumartist,daap.songgenre,daap.songcomposer,daap.songcompilation,daap.songtime,daap.songtracknumber,daap.songdiscnumber,daap.songuserrating,daap.songcontentrating,com.apple.itunes.cloud-id,com.apple.itunes.adam-id,com.apple.itunes.store.subscription-adam-id,com.apple.itunes.store.asset-adam-id,com.apple.itunes.store.reporting-adam-id,com.apple.itunes.store.universal-library-id,com.apple.itunes.extended-media-kind,com.apple.itunes.liked-state,com.apple.itunes.store.cloud-album-id,com.apple.itunes.store.cloud-artist-id";
const DAAP_ITEMS_META_MINIMAL: &str = "dmap.itemid,dmap.itemavailable,dmap.itemname,dmap.itemkind,dmap.itemdateadded,daap.songartist,daap.songalbum,daap.songalbumartist,daap.songtime,daap.songtracknumber,daap.songdiscnumber,com.apple.itunes.adam-id,com.apple.itunes.store.subscription-adam-id,com.apple.itunes.store.universal-library-id,com.apple.itunes.extended-media-kind,com.apple.itunes.liked-state";
const DAAP_CONTAINERS_META_FALLBACK: &str = "dmap.itemid,dmap.itemname,dmap.itemhidden,dmap.parentcontainerid,dmap.itemdateadded,daap.baseplaylist,com.apple.itunes.cloud-id,com.apple.itunes.is-folder,com.apple.itunes.liked-state,com.apple.itunes.store.universal-library-id";

const MAX_DAAP_ITEM_PAGES: usize = 200;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DaapTrack {
    pub daap_id: u32,
    pub cloud_id: i64,
    pub universal_library_id: String,
    pub artist_adam_id: u64,
    pub adam_id: u64,
    pub subscription_adam_id: u64,
    pub title: String,
    pub artist_name: String,
    pub album_name: String,
    pub album_artist: String,
    pub duration_ms: u64,
    pub track_number: u32,
    pub disc_number: u32,
    pub is_explicit: bool,
    pub is_compilation: bool,
    pub extended_media_kind: u32,
    pub liked_state: u8,
    pub user_rating: u8,
    pub date_added_unix: u64,
    pub cloud_album_id: String,
    pub cloud_artist_id: String,
    pub genre: String,
    pub composer: String,
}

impl DaapTrack {
    pub fn is_music_video(&self) -> bool {
        (self.extended_media_kind & 32) != 0 || self.extended_media_kind == 32
    }

    pub fn effective_catalog_id(&self) -> String {
        if self.subscription_adam_id > 0 {
            self.subscription_adam_id.to_string()
        } else if self.adam_id > 0 {
            self.adam_id.to_string()
        } else {
            String::new()
        }
    }

    pub fn effective_library_id(&self) -> String {
        if !self.universal_library_id.trim().is_empty() {
            self.universal_library_id.trim().to_owned()
        } else {
            self.effective_catalog_id()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DaapContainer {
    pub daap_id: u32,
    pub cloud_id: i64,
    pub universal_library_id: String,
    pub global_id: String,
    pub name: String,
    pub description: String,
    pub parent_id: u32,
    pub is_base_playlist: bool,
    pub is_hidden: bool,
    pub is_folder: bool,
    pub is_subscribed: bool,
    pub is_curator_owned: bool,
    pub is_shared: bool,
    pub is_smart: bool,
    pub is_genius: bool,
    pub playlist_kind: u32,
    pub special_playlist: u32,
    pub liked_state: u8,
    pub date_added_unix: u64,
}

impl DaapContainer {
    pub fn is_favorite_songs(&self) -> bool {
        !self.is_folder
            && matches!(
                self.name.trim().to_ascii_lowercase().as_str(),
                "favorite songs" | "favourite songs"
            )
    }

    /// Returns true for system, smart, or Genius containers that Apple Music
    /// hides from the regular playlists list while preserving user folders,
    /// subscribed/curated playlists, and Favourite Songs.
    pub fn is_system_or_smart(&self) -> bool {
        if self.is_folder
            || self.is_favorite_songs()
            || self.is_subscribed
            || self.is_curator_owned
        {
            return false;
        }
        self.is_base_playlist
            || self.is_smart
            || self.is_genius
            || self.playlist_kind == 5
            || self.playlist_kind == 6
            || self.special_playlist > 0
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DaapSubscribedContainer {
    pub container: DaapContainer,
    pub tracks: Vec<DaapTrack>,
}

#[derive(Debug, Clone, Default)]
pub struct DaapLibrarySyncResult {
    pub server_revision: u32,
    pub delta_from_revision: u32,
    pub upserted_items: Vec<DaapTrack>,
    pub deleted_item_ids: Vec<u32>,
    pub upserted_containers: Vec<DaapContainer>,
    pub deleted_container_ids: Vec<u32>,
}

impl DaapLibrarySyncResult {
    pub fn is_full_snapshot(&self) -> bool {
        self.delta_from_revision == 0
    }

    pub fn items_changed(&self) -> bool {
        !self.upserted_items.is_empty() || !self.deleted_item_ids.is_empty()
    }

    pub fn containers_changed(&self) -> bool {
        self.upserted_containers.iter().any(|c| !c.is_base_playlist)
            || !self.deleted_container_ids.is_empty()
    }
}

pub(crate) fn check_revision(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
) -> Result<u32, AppleStoreError> {
    let bag = resolve_cloud_bag_urls(client, session)?;
    let daap = DaapSession::open(client, session, &bag.daap_base_url)?;
    daap.update_revision()
}

pub(crate) fn sync_library(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    since_revision: u32,
) -> Result<DaapLibrarySyncResult, AppleStoreError> {
    let bag = resolve_cloud_bag_urls(client, session)?;
    let daap = DaapSession::open(client, session, &bag.daap_base_url)?;

    let server_revision = daap.update_revision()?;
    if since_revision > 0 && since_revision == server_revision {
        return Ok(DaapLibrarySyncResult {
            server_revision,
            delta_from_revision: since_revision,
            ..Default::default()
        });
    }

    let db_id = daap.database_id(server_revision)?;

    let (effective_delta, (upserted_items, deleted_item_ids)) =
        match fetch_items_all(&daap, db_id, server_revision, since_revision) {
            Ok(parsed) => (since_revision, parsed),
            Err(_) if since_revision > 0 => {
                let parsed = fetch_items_all(&daap, db_id, server_revision, 0)?;
                (0, parsed)
            }
            Err(err) => return Err(err),
        };

    let containers_body = fetch_containers_raw(&daap, db_id, server_revision, effective_delta)
        .or_else(|err| {
            if effective_delta > 0 {
                fetch_containers_raw(&daap, db_id, server_revision, 0)
            } else {
                Err(err)
            }
        })?;

    let (mut upserted_containers, deleted_container_ids) =
        parse_containers_response(&containers_body);

    // Step 2 (matching Apple Music Android's `DAAPSubscribedContainersRequest`):
    // Subscribed/curated and friend-shared containers arrive from `/containers`
    // as stubs (often missing `minm` / description). Fetch their full metadata
    // via `POST /databases/{id}/subscribed-containers`.
    let mut sub_ids: Vec<u32> = upserted_containers
        .iter()
        .filter(|c| {
            c.daap_id > 0
                && !c.is_base_playlist
                && !c.is_folder
                && (c.is_subscribed || c.is_curator_owned || c.name.trim().is_empty())
        })
        .map(|c| c.daap_id)
        .collect();
    sub_ids.sort_unstable();
    sub_ids.dedup();
    for chunk in sub_ids.chunks(50) {
        match fetch_subscribed_containers_raw(&daap, db_id, server_revision, chunk) {
            Ok(body) => {
                let hydrated = parse_subscribed_containers_response(&body);
                merge_subscribed_containers(&mut upserted_containers, &hydrated);
            }
            Err(err) => {
                eprintln!("[amuseic-daap] subscribed-containers batch failed: {err}");
            }
        }
    }

    Ok(DaapLibrarySyncResult {
        server_revision,
        delta_from_revision: effective_delta,
        upserted_items,
        deleted_item_ids,
        upserted_containers,
        deleted_container_ids,
    })
}

pub(crate) fn fetch_container_items(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    container_id: u32,
    playlist_ref: &str,
) -> Result<Vec<DaapTrack>, AppleStoreError> {
    let bag = resolve_cloud_bag_urls(client, session)?;
    let daap = DaapSession::open(client, session, &bag.daap_base_url)?;
    let server_revision = daap.update_revision()?;
    let db_id = daap.database_id(server_revision)?;

    let resolved_cid = if container_id > 0 {
        container_id
    } else {
        let trimmed = playlist_ref.trim();
        let body = fetch_containers_raw(&daap, db_id, server_revision, 0)?;
        let (containers, _) = parse_containers_response(&body);
        containers
            .iter()
            .find(|c| {
                !c.is_base_playlist
                    && (!trimmed.is_empty()
                        && (c.universal_library_id == trimmed
                            || c.global_id == trimmed
                            || format!("daap.pl.{}", c.daap_id) == trimmed
                            || c.name.eq_ignore_ascii_case(trimmed)))
            })
            .map(|c| c.daap_id)
            .filter(|&cid| cid > 0)
            .ok_or_else(|| {
                AppleStoreError::Store(format!(
                    "DAAP playlist '{trimmed}' not found in cloud containers"
                ))
            })?
    };

    let url = format!(
        "{}/databases/{db_id}/containers/{resolved_cid}/items?session-id={}&revision-number={server_revision}&delta=0&meta={DAAP_ITEMS_META}",
        daap.base_url(),
        daap.session_id()
    );
    let items_res = match daap.get(&url, "DAAP container items") {
        Ok(b) => Ok(parse_items_response(&b).0),
        Err(first_err) => {
            eprintln!(
                "[amuseic-daap] primary container items meta failed ({first_err}); retrying with minimal meta"
            );
            let fallback_url = format!(
                "{}/databases/{db_id}/containers/{resolved_cid}/items?session-id={}&revision-number={server_revision}&delta=0&meta={DAAP_ITEMS_META_MINIMAL}",
                daap.base_url(),
                daap.session_id()
            );
            daap.get(&fallback_url, "DAAP container items")
                .map(|b| parse_items_response(&b).0)
        }
    };

    match items_res {
        Ok(items) if !items.is_empty() => Ok(items),
        Ok(empty) => {
            // Subscribed/curated and friend-shared playlists often return 0 items
            // from `/containers/{cid}/items` and serve their tracks (`aeAi`) via
            // `POST /databases/{id}/subscribed-containers`.
            if let Ok(sub_body) =
                fetch_subscribed_containers_raw(&daap, db_id, server_revision, &[resolved_cid])
            {
                let subs = parse_subscribed_containers_response(&sub_body);
                if let Some(matched) = subs
                    .into_iter()
                    .find(|s| s.container.daap_id == resolved_cid || !s.tracks.is_empty())
                    && !matched.tracks.is_empty()
                {
                    return Ok(matched.tracks);
                }
            }
            Ok(empty)
        }
        Err(items_err) => {
            if let Ok(sub_body) =
                fetch_subscribed_containers_raw(&daap, db_id, server_revision, &[resolved_cid])
            {
                let subs = parse_subscribed_containers_response(&sub_body);
                if let Some(matched) = subs
                    .into_iter()
                    .find(|s| s.container.daap_id == resolved_cid || !s.tracks.is_empty())
                {
                    return Ok(matched.tracks);
                }
            }
            Err(items_err)
        }
    }
}

fn build_items_request_payload(meta: &str, pagination_token: Option<&str>) -> Vec<u8> {
    let mut inner = Vec::with_capacity(meta.len() + 64);
    if let Some(token) = pagination_token.filter(|t| !t.is_empty()) {
        dmap::push_atom(&mut inner, b"mpag", token.as_bytes());
    }
    dmap::push_atom(&mut inner, b"meta", meta.as_bytes());
    let mut body = Vec::with_capacity(inner.len() + 8);
    dmap::push_atom(&mut body, b"adsr", &inner);
    body
}

fn build_items_url(
    daap_base_url: &str,
    db_id: u32,
    session_id: u32,
    revision: u32,
    delta: u32,
) -> String {
    if delta > 0 && revision > delta {
        format!(
            "{daap_base_url}/databases/{db_id}/items?session-id={session_id}&meta=all&revision-number={revision}&delta={delta}"
        )
    } else {
        format!("{daap_base_url}/databases/{db_id}/items?session-id={session_id}&meta=all")
    }
}

pub(crate) fn fetch_items_all(
    daap: &DaapSession,
    db_id: u32,
    revision: u32,
    delta: u32,
) -> Result<(Vec<DaapTrack>, Vec<u32>), AppleStoreError> {
    match fetch_items_with_meta(daap, db_id, revision, delta, DAAP_ITEMS_META) {
        Ok(res) => Ok(res),
        Err(first_err) => {
            eprintln!(
                "[amuseic-daap] primary items meta failed ({first_err}); retrying with minimal meta"
            );
            fetch_items_with_meta(daap, db_id, revision, delta, DAAP_ITEMS_META_MINIMAL)
        }
    }
}

fn fetch_items_with_meta(
    daap: &DaapSession,
    db_id: u32,
    revision: u32,
    delta: u32,
    meta: &str,
) -> Result<(Vec<DaapTrack>, Vec<u32>), AppleStoreError> {
    let url = build_items_url(daap.base_url(), db_id, daap.session_id(), revision, delta);
    let mut all_items = Vec::new();
    let mut all_deleted = Vec::new();
    let mut next_token: Option<String> = None;

    for _ in 0..MAX_DAAP_ITEM_PAGES {
        let payload = build_items_request_payload(meta, next_token.as_deref());
        let body = daap.post_dmap(&url, &payload, "DAAP items")?;
        let (mut items, mut deleted, page_token) = parse_items_response_page(&body);
        all_items.append(&mut items);
        all_deleted.append(&mut deleted);
        match page_token {
            Some(token) if Some(token.as_str()) != next_token.as_deref() => {
                next_token = Some(token);
            }
            _ => break,
        }
    }

    Ok((all_items, all_deleted))
}

fn build_containers_url(
    daap_base_url: &str,
    db_id: u32,
    session_id: u32,
    revision: u32,
    delta: u32,
    meta: &str,
    supported_features: bool,
) -> String {
    let mut url = format!(
        "{daap_base_url}/databases/{db_id}/containers?session-id={session_id}&meta={meta}"
    );
    if supported_features {
        url.push_str("&supportedFeatures=1");
    }
    if delta > 0 && revision > delta {
        url.push_str(&format!("&revision-number={revision}&delta={delta}"));
    }
    url
}

pub(crate) fn fetch_containers_raw(
    daap: &DaapSession,
    db_id: u32,
    revision: u32,
    delta: u32,
) -> Result<Vec<u8>, AppleStoreError> {
    // Request `meta=all&supportedFeatures=1` (matching Apple Music Android's
    // `DAAPDatabasePlaylistsRequest`), omitting `revision-number`/`delta` on
    // full sync (`delta == 0`).
    let url = build_containers_url(
        daap.base_url(),
        db_id,
        daap.session_id(),
        revision,
        delta,
        "all",
        true,
    );
    match daap.get(&url, "DAAP containers") {
        Ok(body) => Ok(body),
        Err(first_err) => {
            eprintln!(
                "[amuseic-daap] primary containers meta=all failed ({first_err}); retrying with fallback meta"
            );
            let fallback_url = build_containers_url(
                daap.base_url(),
                db_id,
                daap.session_id(),
                revision,
                delta,
                DAAP_CONTAINERS_META_FALLBACK,
                false,
            );
            daap.get(&fallback_url, "DAAP containers")
        }
    }
}

fn build_subscribed_containers_payload(revision: u32, container_ids: &[u32]) -> Vec<u8> {
    let mut mida_inner = Vec::with_capacity(container_ids.len() * 12);
    for &cid in container_ids {
        if cid > 0 {
            dmap::push_atom(&mut mida_inner, b"miid", &cid.to_be_bytes());
        }
    }
    let mut ajsc_inner = Vec::with_capacity(mida_inner.len() + 32);
    dmap::push_atom(&mut ajsc_inner, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut ajsc_inner, b"mikd", &[1u8]);
    dmap::push_atom(&mut ajsc_inner, b"mida", &mida_inner);
    let mut body = Vec::with_capacity(ajsc_inner.len() + 8);
    dmap::push_atom(&mut body, b"ajsC", &ajsc_inner);
    body
}

pub(crate) fn fetch_subscribed_containers_raw(
    daap: &DaapSession,
    db_id: u32,
    revision: u32,
    container_ids: &[u32],
) -> Result<Vec<u8>, AppleStoreError> {
    let payload = build_subscribed_containers_payload(revision, container_ids);
    let url = format!(
        "{}/databases/{db_id}/subscribed-containers?session-id={}&supportedFeatures=1",
        daap.base_url(),
        daap.session_id()
    );
    daap.post_dmap(&url, &payload, "DAAP subscribed containers")
}

fn merge_subscribed_containers(
    containers: &mut [DaapContainer],
    hydrated: &[DaapSubscribedContainer],
) {
    for sub in hydrated {
        let sc = &sub.container;
        let target = containers.iter_mut().find(|c| {
            (sc.daap_id > 0 && c.daap_id == sc.daap_id)
                || (!sc.global_id.is_empty() && c.global_id == sc.global_id)
        });
        let Some(target) = target else {
            continue;
        };
        if target.name.trim().is_empty() && !sc.name.trim().is_empty() {
            target.name = sc.name.clone();
        }
        if target.description.trim().is_empty() && !sc.description.trim().is_empty() {
            target.description = sc.description.clone();
        }
        if target.global_id.trim().is_empty() && !sc.global_id.trim().is_empty() {
            target.global_id = sc.global_id.clone();
        }
        if target.universal_library_id.trim().is_empty()
            && !sc.universal_library_id.trim().is_empty()
        {
            target.universal_library_id = sc.universal_library_id.clone();
        }
        if sc.is_subscribed {
            target.is_subscribed = true;
        }
        if sc.is_curator_owned {
            target.is_curator_owned = true;
        }
        if sc.is_shared {
            target.is_shared = true;
        }
        if target.date_added_unix == 0 && sc.date_added_unix > 0 {
            target.date_added_unix = sc.date_added_unix;
        }
    }
}

fn collect_mudl_ids(buf: &[u8], out: &mut Vec<u32>) {
    for (tag, payload) in dmap::iter_atoms(buf) {
        if (&tag == b"mlid" || &tag == b"miid")
            && let Some(id) = dmap::decode_uint(payload)
        {
            out.push(id as u32);
        }
    }
}

pub fn parse_items_response(data: &[u8]) -> (Vec<DaapTrack>, Vec<u32>) {
    let (items, deleted, _) = parse_items_response_page(data);
    (items, deleted)
}

fn parse_items_response_page(data: &[u8]) -> (Vec<DaapTrack>, Vec<u32>, Option<String>) {
    let mut items = Vec::new();
    let mut deleted = Vec::new();
    let mut pagination_token = None;

    fn walk(
        buf: &[u8],
        items: &mut Vec<DaapTrack>,
        deleted: &mut Vec<u32>,
        pagination_token: &mut Option<String>,
    ) {
        for (tag, payload) in dmap::iter_atoms(buf) {
            if &tag == b"mlit" {
                if let Some(track) = parse_track_mlit(payload) {
                    items.push(track);
                }
            } else if &tag == b"mudl" {
                collect_mudl_ids(payload, deleted);
            } else if &tag == b"mpag" {
                if let Some(token) = dmap::decode_str(payload) {
                    *pagination_token = Some(token);
                }
            } else if dmap::is_container(tag) {
                walk(payload, items, deleted, pagination_token);
            }
        }
    }

    walk(data, &mut items, &mut deleted, &mut pagination_token);
    (items, deleted, pagination_token)
}

fn parse_track_mlit(buf: &[u8]) -> Option<DaapTrack> {
    let mut track = DaapTrack::default();
    for (tag, val) in dmap::iter_atoms(buf) {
        match &tag {
            b"miid" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.daap_id = v as u32;
                }
            }
            b"aeCI" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.cloud_id = v as i64;
                }
            }
            b"ulid" | b"aeUL" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.universal_library_id = s;
                }
            }
            b"aeAi" | b"aeSI" | b"asai" => {
                if let Some(v) = dmap::decode_uint(val)
                    && v > 0
                {
                    track.adam_id = v;
                }
            }
            b"ajaa" | b"ajra" => {
                if track.adam_id == 0
                    && let Some(v) = dmap::decode_uint(val)
                    && v > 0
                {
                    track.adam_id = v;
                }
            }
            b"aeAI" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.artist_adam_id = v;
                }
            }
            b"ajsa" | b"aeS2" => {
                if let Some(v) = dmap::decode_uint(val)
                    && v > 0
                {
                    track.subscription_adam_id = v;
                }
            }
            b"minm" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.title = s;
                }
            }
            b"asar" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.artist_name = s;
                }
            }
            b"asal" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.album_name = s;
                }
            }
            b"asaa" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.album_artist = s;
                }
            }
            b"astm" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.duration_ms = v;
                }
            }
            b"astn" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.track_number = v as u32;
                }
            }
            b"asdn" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.disc_number = v as u32;
                }
            }
            b"ascr" | b"aeCR" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.is_explicit = v == 1;
                }
            }
            b"aeMK" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.extended_media_kind = v as u32;
                }
            }
            b"aels" | b"aeLS" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.liked_state = v as u8;
                }
            }
            b"asur" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.user_rating = v as u8;
                }
            }
            b"asda" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.date_added_unix = v;
                }
            }
            b"asdm" => {
                if track.date_added_unix == 0
                    && let Some(v) = dmap::decode_uint(val)
                {
                    track.date_added_unix = v;
                }
            }
            b"arid" | b"aeCA" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.cloud_artist_id = s;
                }
            }
            b"ajAi" | b"aeCL" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.cloud_album_id = s;
                }
            }
            b"asgn" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.genre = s;
                }
            }
            b"ascp" => {
                if let Some(s) = dmap::decode_str(val) {
                    track.composer = s;
                }
            }
            b"asco" => {
                if let Some(v) = dmap::decode_uint(val) {
                    track.is_compilation = v != 0;
                }
            }
            _ => {}
        }
    }

    if track.daap_id == 0
        && track.universal_library_id.is_empty()
        && track.title.is_empty()
        && track.adam_id == 0
        && track.subscription_adam_id == 0
    {
        return None;
    }
    Some(track)
}

pub fn parse_containers_response(data: &[u8]) -> (Vec<DaapContainer>, Vec<u32>) {
    let mut containers = Vec::new();
    let mut deleted = Vec::new();

    fn walk(buf: &[u8], containers: &mut Vec<DaapContainer>, deleted: &mut Vec<u32>) {
        for (tag, payload) in dmap::iter_atoms(buf) {
            if &tag == b"mlit" {
                if let Some(c) = parse_container_mlit(payload) {
                    containers.push(c);
                }
            } else if &tag == b"mudl" {
                collect_mudl_ids(payload, deleted);
            } else if dmap::is_container(tag) {
                walk(payload, containers, deleted);
            }
        }
    }

    walk(data, &mut containers, &mut deleted);
    (containers, deleted)
}

pub fn parse_subscribed_containers_response(data: &[u8]) -> Vec<DaapSubscribedContainer> {
    let mut out = Vec::new();

    fn walk(buf: &[u8], out: &mut Vec<DaapSubscribedContainer>) {
        for (tag, payload) in dmap::iter_atoms(buf) {
            if &tag == b"mlit" {
                if let Some(container) = parse_container_mlit(payload) {
                    let mut tracks = Vec::new();
                    for (sub_tag, sub_val) in dmap::iter_atoms(payload) {
                        if &sub_tag == b"apsn" || &sub_tag == b"apso" {
                            let (mut parsed, _) = parse_items_response(sub_val);
                            tracks.append(&mut parsed);
                        }
                    }
                    out.push(DaapSubscribedContainer { container, tracks });
                }
            } else if dmap::is_container(tag) && &tag != b"apsn" && &tag != b"apso" {
                walk(payload, out);
            }
        }
    }

    walk(data, &mut out);
    out
}

fn parse_container_mlit(buf: &[u8]) -> Option<DaapContainer> {
    let mut c = DaapContainer::default();
    for (tag, val) in dmap::iter_atoms(buf) {
        match &tag {
            b"miid" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.daap_id = v as u32;
                }
            }
            b"aeCI" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.cloud_id = v as i64;
                }
            }
            b"ajPG" | b"aePG" => {
                if let Some(s) = dmap::decode_str(val)
                    && !s.trim().is_empty()
                {
                    c.global_id = s;
                }
            }
            b"ulid" | b"aeUL" => {
                if let Some(s) = dmap::decode_str(val)
                    && !s.trim().is_empty()
                {
                    c.universal_library_id = s;
                }
            }
            b"minm" => {
                if let Some(s) = dmap::decode_str(val) {
                    c.name = s;
                }
            }
            b"aeds" => {
                if let Some(s) = dmap::decode_str(val) {
                    c.description = s;
                }
            }
            b"mpco" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.parent_id = v as u32;
                }
            }
            b"abpl" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.is_base_playlist = v != 0;
                }
            }
            b"mihd" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.is_hidden = v != 0;
                }
            }
            b"aeFP" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.is_folder = v != 0;
                }
            }
            b"aeSP" => {
                if let Some(v) = dmap::decode_uint(val)
                    && v != 0
                {
                    c.is_smart = true;
                }
            }
            b"aePD" => {
                if !val.is_empty() {
                    c.is_smart = true;
                }
            }
            b"aeGS" => {
                c.is_genius = true;
            }
            b"aePK" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.playlist_kind = v as u32;
                    if v == 5 {
                        c.is_genius = true;
                    }
                }
            }
            b"aePS" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.special_playlist = v as u32;
                }
            }
            b"ajSU" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.is_subscribed = v != 0;
                }
            }
            b"ajCO" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.is_curator_owned = v != 0;
                }
            }
            b"ajSH" | b"ajiv" => {
                if let Some(v) = dmap::decode_uint(val)
                    && v != 0
                {
                    c.is_shared = true;
                }
            }
            b"aels" | b"aeLS" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.liked_state = v as u8;
                }
            }
            b"asda" | b"medc" => {
                if let Some(v) = dmap::decode_uint(val) {
                    c.date_added_unix = v;
                }
            }
            b"asdm"
                if c.date_added_unix == 0
                    && let Some(v) = dmap::decode_uint(val) =>
            {
                c.date_added_unix = v;
            }
            _ => {}
        }
    }

    if c.daap_id == 0
        && c.universal_library_id.is_empty()
        && c.global_id.is_empty()
        && c.name.is_empty()
    {
        return None;
    }
    Some(c)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atom(code: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + payload.len());
        dmap::push_atom(&mut out, code, payload);
        out
    }

    #[test]
    fn parses_daap_items_and_deleted_ids() {
        let mut mlit = Vec::new();
        mlit.extend_from_slice(&atom(b"miid", &42u32.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"aeUL", b"i.ABC123"));
        mlit.extend_from_slice(&atom(b"aeAI", &655714856u64.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"aeSI", &1440857780u64.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"aeS2", &1440857781u64.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"minm", b"Sayang"));
        mlit.extend_from_slice(&atom(b"asar", b"Via Vallen"));
        mlit.extend_from_slice(&atom(b"asal", b"Sayang - Single"));
        mlit.extend_from_slice(&atom(b"astm", &306_000u32.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"astn", &1u16.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"asdn", &1u16.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"aels", &[2u8]));
        mlit.extend_from_slice(&atom(b"ascr", &[1u8]));

        let mlcl = atom(b"mlcl", &atom(b"mlit", &mlit));
        let mudl = atom(b"mudl", &atom(b"mlid", &99u32.to_be_bytes()));
        let mut adbs_body = Vec::new();
        adbs_body.extend_from_slice(&mlcl);
        adbs_body.extend_from_slice(&mudl);
        let adbs = atom(b"adbs", &adbs_body);

        let (items, deleted) = parse_items_response(&adbs);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].daap_id, 42);
        assert_eq!(items[0].artist_adam_id, 655714856);
        assert_eq!(items[0].adam_id, 1440857780);
        assert_eq!(items[0].effective_library_id(), "i.ABC123");
        assert_eq!(items[0].effective_catalog_id(), "1440857781");
        assert_eq!(items[0].title, "Sayang");
        assert_eq!(items[0].artist_name, "Via Vallen");
        assert_eq!(items[0].album_name, "Sayang - Single");
        assert_eq!(items[0].duration_ms, 306_000);
        assert_eq!(items[0].liked_state, 2);
        assert!(items[0].is_explicit);
        assert!(!items[0].is_music_video());
        assert_eq!(deleted, vec![99]);
    }

    #[test]
    fn parses_daap_containers_and_base_playlist_flag() {
        let mut base = Vec::new();
        base.extend_from_slice(&atom(b"miid", &1u32.to_be_bytes()));
        base.extend_from_slice(&atom(b"minm", b"Library"));
        base.extend_from_slice(&atom(b"abpl", &[1u8]));

        let mut pl = Vec::new();
        pl.extend_from_slice(&atom(b"miid", &7u32.to_be_bytes()));
        pl.extend_from_slice(&atom(b"aePG", b"p.nahjong"));
        pl.extend_from_slice(&atom(b"minm", b"Nahjong"));

        let mut hidden = Vec::new();
        hidden.extend_from_slice(&atom(b"miid", &8u32.to_be_bytes()));
        hidden.extend_from_slice(&atom(b"mihd", &[1u8]));

        let mut mlcl_body = Vec::new();
        mlcl_body.extend_from_slice(&atom(b"mlit", &base));
        mlcl_body.extend_from_slice(&atom(b"mlit", &pl));
        mlcl_body.extend_from_slice(&atom(b"mlit", &hidden));
        let aply = atom(b"aply", &atom(b"mlcl", &mlcl_body));

        let (containers, deleted) = parse_containers_response(&aply);
        assert!(deleted.is_empty());
        assert_eq!(containers.len(), 3);
        assert!(containers[0].is_base_playlist);
        assert!(!containers[0].is_hidden);
        assert!(!containers[1].is_base_playlist);
        assert!(!containers[1].is_hidden);
        assert_eq!(containers[1].global_id, "p.nahjong");
        assert_eq!(containers[1].name, "Nahjong");
        assert!(containers[2].is_hidden);
        assert!(containers[2].name.is_empty());
    }

    #[test]
    fn builds_adsr_items_request_payload_and_parses_pagination_token() {
        let payload = build_items_request_payload("dmap.itemid,dmap.itemname", Some("page-2"));
        assert_eq!(&payload[..4], b"adsr");
        let inner_len = u32::from_be_bytes(payload[4..8].try_into().unwrap()) as usize;
        assert_eq!(inner_len, payload.len() - 8);

        let inner = &payload[8..];
        assert_eq!(&inner[..4], b"mpag");
        let mpag_len = u32::from_be_bytes(inner[4..8].try_into().unwrap()) as usize;
        assert_eq!(&inner[8..8 + mpag_len], b"page-2");
        let meta_start = 8 + mpag_len;
        assert_eq!(&inner[meta_start..meta_start + 4], b"meta");

        let full_url = build_items_url("https://example.test/daap", 1, 99, 500, 0);
        assert!(full_url.ends_with("/databases/1/items?session-id=99&meta=all"));
        let delta_url = build_items_url("https://example.test/daap", 1, 99, 500, 490);
        assert!(
            delta_url.ends_with(
                "/databases/1/items?session-id=99&meta=all&revision-number=500&delta=490"
            )
        );

        let mut adbs_body = Vec::new();
        adbs_body.extend_from_slice(&atom(b"mpag", b"next-cursor-token"));
        let adbs = atom(b"adbs", &adbs_body);
        let (items, deleted, token) = parse_items_response_page(&adbs);
        assert!(items.is_empty());
        assert!(deleted.is_empty());
        assert_eq!(token.as_deref(), Some("next-cursor-token"));
    }

    #[test]
    fn parses_android_mlcore_4cc_tags() {
        let mut mlit = Vec::new();
        mlit.extend_from_slice(&atom(b"miid", &182857738u32.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"ulid", b"i.REALULID99"));
        mlit.extend_from_slice(&atom(b"ajsa", &1615466793u64.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"aeAi", &1615466790u64.to_be_bytes()));
        mlit.extend_from_slice(&atom(b"ajAi", b"l.ALBUM1"));
        mlit.extend_from_slice(&atom(b"arid", b"r.ARTIST1"));
        mlit.extend_from_slice(&atom(b"aels", &[2u8]));
        mlit.extend_from_slice(&atom(b"minm", b"Test Song"));
        let mlcl = atom(b"mlcl", &atom(b"mlit", &mlit));
        let resp = atom(b"adbs", &mlcl);
        let (tracks, _) = parse_items_response(&resp);
        assert_eq!(tracks.len(), 1);
        let t = &tracks[0];
        assert_eq!(t.universal_library_id, "i.REALULID99");
        assert_eq!(t.subscription_adam_id, 1615466793);
        assert_eq!(t.adam_id, 1615466790);
        assert_eq!(t.cloud_album_id, "l.ALBUM1");
        assert_eq!(t.cloud_artist_id, "r.ARTIST1");
        assert_eq!(t.liked_state, 2);
        assert_eq!(t.effective_library_id(), "i.REALULID99");
        assert_eq!(t.effective_catalog_id(), "1615466793");
    }

    #[test]
    fn parses_curated_subscribed_container_ajpg_and_flags() {
        let mut curated = Vec::new();
        curated.extend_from_slice(&atom(b"miid", &42u32.to_be_bytes()));
        curated.extend_from_slice(&atom(b"ajPG", b"pl.f4d106fed2bd41149aaacabb233eb5eb"));
        curated.extend_from_slice(&atom(b"ajSU", &[1u8]));
        curated.extend_from_slice(&atom(b"ajCO", &[1u8]));

        let mut ulid_only = Vec::new();
        ulid_only.extend_from_slice(&atom(b"miid", &43u32.to_be_bytes()));
        ulid_only.extend_from_slice(&atom(b"ulid", b"p.USERPLAYLIST1"));
        ulid_only.extend_from_slice(&atom(b"minm", b"My Mix"));

        let mut published_user = Vec::new();
        published_user.extend_from_slice(&atom(b"miid", &44u32.to_be_bytes()));
        published_user.extend_from_slice(&atom(b"ulid", b"p.USERPUBLISHED"));
        published_user.extend_from_slice(&atom(b"ajPG", b"pl.u-USERPUBLISHED"));
        published_user.extend_from_slice(&atom(b"ajSH", &[1u8]));
        published_user.extend_from_slice(&atom(b"ajSU", &[0u8]));
        published_user.extend_from_slice(&atom(b"ajCO", &[0u8]));
        published_user.extend_from_slice(&atom(b"minm", b"Shared Mix"));

        let mut mlcl_body = Vec::new();
        mlcl_body.extend_from_slice(&atom(b"mlit", &curated));
        mlcl_body.extend_from_slice(&atom(b"mlit", &ulid_only));
        mlcl_body.extend_from_slice(&atom(b"mlit", &published_user));
        let aply = atom(b"aply", &atom(b"mlcl", &mlcl_body));

        let (containers, _) = parse_containers_response(&aply);
        assert_eq!(containers.len(), 3);
        assert_eq!(
            containers[0].global_id,
            "pl.f4d106fed2bd41149aaacabb233eb5eb"
        );
        assert!(containers[0].universal_library_id.is_empty());
        assert!(containers[0].is_subscribed);
        assert!(containers[0].is_curator_owned);
        assert!(containers[0].name.is_empty());

        assert_eq!(containers[1].universal_library_id, "p.USERPLAYLIST1");
        assert!(containers[1].global_id.is_empty());
        assert!(!containers[1].is_subscribed);
        assert!(!containers[1].is_curator_owned);
        assert!(!containers[1].is_shared);
        assert_eq!(containers[1].name, "My Mix");

        assert_eq!(containers[2].universal_library_id, "p.USERPUBLISHED");
        assert_eq!(containers[2].global_id, "pl.u-USERPUBLISHED");
        assert!(containers[2].is_shared);
        assert!(!containers[2].is_subscribed);
        assert!(!containers[2].is_curator_owned);
        assert_eq!(containers[2].name, "Shared Mix");
    }

    #[test]
    fn builds_ajsc_subscribed_containers_payload_and_parses_ajsr_response() {
        let payload = build_subscribed_containers_payload(777, &[101, 202, 0]);
        assert_eq!(&payload[..4], b"ajsC");
        let ajsc_body = &payload[8..];
        let atoms: Vec<([u8; 4], &[u8])> = dmap::iter_atoms(ajsc_body).collect();
        assert_eq!(atoms.len(), 3);
        assert_eq!(&atoms[0].0, b"musr");
        assert_eq!(dmap::decode_uint(atoms[0].1), Some(777));
        assert_eq!(&atoms[1].0, b"mikd");
        assert_eq!(dmap::decode_uint(atoms[1].1), Some(1));
        assert_eq!(&atoms[2].0, b"mida");
        let ids: Vec<u32> = dmap::iter_atoms(atoms[2].1)
            .filter(|(t, _)| t == b"miid")
            .filter_map(|(_, v)| dmap::decode_uint(v).map(|n| n as u32))
            .collect();
        assert_eq!(ids, vec![101, 202]);

        let mut t1 = Vec::new();
        t1.extend_from_slice(&atom(b"aeAi", &1440857780u64.to_be_bytes()));
        let mut t2 = Vec::new();
        t2.extend_from_slice(&atom(b"aeAi", &1440857781u64.to_be_bytes()));
        let mut tracks_mlcl = Vec::new();
        tracks_mlcl.extend_from_slice(&atom(b"mlit", &t1));
        tracks_mlcl.extend_from_slice(&atom(b"mlit", &t2));
        let apsn = atom(b"apsn", &atom(b"mlcl", &tracks_mlcl));

        let mut pl_mlit = Vec::new();
        pl_mlit.extend_from_slice(&atom(b"miid", &101u32.to_be_bytes()));
        pl_mlit.extend_from_slice(&atom(b"ajPG", b"pl.u-friend123"));
        pl_mlit.extend_from_slice(&atom(b"minm", b"Friend Roadtrip"));
        pl_mlit.extend_from_slice(&atom(b"aeds", b"Shared with friends"));
        pl_mlit.extend_from_slice(&atom(b"ajSU", &[1u8]));
        pl_mlit.extend_from_slice(&apsn);

        let ajsr = atom(
            b"ajsR",
            &atom(b"aply", &atom(b"mlcl", &atom(b"mlit", &pl_mlit))),
        );
        let parsed = parse_subscribed_containers_response(&ajsr);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].container.daap_id, 101);
        assert_eq!(parsed[0].container.global_id, "pl.u-friend123");
        assert_eq!(parsed[0].container.name, "Friend Roadtrip");
        assert_eq!(parsed[0].container.description, "Shared with friends");
        assert!(parsed[0].container.is_subscribed);
        assert_eq!(parsed[0].tracks.len(), 2);
        assert_eq!(parsed[0].tracks[0].effective_catalog_id(), "1440857780");
        assert_eq!(parsed[0].tracks[1].effective_catalog_id(), "1440857781");

        let mut stubs = vec![DaapContainer {
            daap_id: 101,
            global_id: "pl.u-friend123".into(),
            is_subscribed: true,
            ..Default::default()
        }];
        merge_subscribed_containers(&mut stubs, &parsed);
        assert_eq!(stubs[0].name, "Friend Roadtrip");
        assert_eq!(stubs[0].description, "Shared with friends");
    }

    #[test]
    fn containers_url_omits_delta_on_full_sync_and_filters_smart_genius() {
        let full = build_containers_url("https://example.test/daap", 1, 99, 500, 0, "all", true);
        assert_eq!(
            full,
            "https://example.test/daap/databases/1/containers?session-id=99&meta=all&supportedFeatures=1"
        );
        let delta =
            build_containers_url("https://example.test/daap", 1, 99, 500, 490, "all", true);
        assert_eq!(
            delta,
            "https://example.test/daap/databases/1/containers?session-id=99&meta=all&supportedFeatures=1&revision-number=500&delta=490"
        );

        let mut smart = Vec::new();
        smart.extend_from_slice(&atom(b"miid", &50u32.to_be_bytes()));
        smart.extend_from_slice(&atom(b"minm", b"Recently Played"));
        smart.extend_from_slice(&atom(b"aeSP", &[1u8]));

        let mut fav = Vec::new();
        fav.extend_from_slice(&atom(b"miid", &51u32.to_be_bytes()));
        fav.extend_from_slice(&atom(b"minm", b"Favourite Songs"));
        fav.extend_from_slice(&atom(b"aeSP", &[1u8]));

        let mut genius = Vec::new();
        genius.extend_from_slice(&atom(b"miid", &52u32.to_be_bytes()));
        genius.extend_from_slice(&atom(b"minm", b"Genius Mix 1"));
        genius.extend_from_slice(&atom(b"aePK", &5u32.to_be_bytes()));

        let mut folder = Vec::new();
        folder.extend_from_slice(&atom(b"miid", &53u32.to_be_bytes()));
        folder.extend_from_slice(&atom(b"minm", b"Work"));
        folder.extend_from_slice(&atom(b"aeFP", &[1u8]));
        folder.extend_from_slice(&atom(b"aeSP", &[1u8]));

        let mut mlcl = Vec::new();
        mlcl.extend_from_slice(&atom(b"mlit", &smart));
        mlcl.extend_from_slice(&atom(b"mlit", &fav));
        mlcl.extend_from_slice(&atom(b"mlit", &genius));
        mlcl.extend_from_slice(&atom(b"mlit", &folder));
        let aply = atom(b"aply", &atom(b"mlcl", &mlcl));

        let (containers, _) = parse_containers_response(&aply);
        assert_eq!(containers.len(), 4);
        assert!(containers[0].is_system_or_smart());
        assert!(!containers[1].is_system_or_smart());
        assert!(containers[1].is_favorite_songs());
        assert!(containers[2].is_system_or_smart());
        assert!(containers[2].is_genius);
        assert!(!containers[3].is_system_or_smart());
        assert!(containers[3].is_folder);
    }
}
