use super::dmap;
use super::library::{fetch_containers_raw, fetch_items_all, parse_containers_response};
use super::session::DaapSession;
use crate::client::AppleStoreError;
use crate::cloud_bag::resolve_cloud_bag_urls;
use crate::ffi::{aauth_client, aauth_store_session};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DaapMutationResult {
    pub server_revision: u32,
    pub update_required: bool,
    pub added_daap_id: u32,
    pub playlist_global_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DaapAddTarget {
    AdamId { adam_id: u64, is_container: bool },
    PlaylistGlobalId(String),
    CloudId { cloud_id: u32, is_container: bool },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DaapPlaylistTrackRef {
    DaapId(u32),
    AdamId(u64),
}

fn unix_timestamp_u32() -> u32 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0)
}

fn open_session_and_db(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
) -> Result<(DaapSession, u32, u32), AppleStoreError> {
    let bag = resolve_cloud_bag_urls(client, session)?;
    let daap = DaapSession::open(client, session, &bag.daap_base_url)?;
    let revision = daap.update_revision()?;
    let db_id = daap.database_id(revision)?;
    Ok((daap, db_id, revision))
}

fn parse_mutation_response(
    status: u16,
    body: &[u8],
    label: &str,
) -> Result<DaapMutationResult, AppleStoreError> {
    if !(200..300).contains(&status) {
        return Err(AppleStoreError::Store(format!(
            "{label} returned HTTP {status}{}",
            dmap::format_body_snippet(body)
        )));
    }
    let mstt = dmap::parse_u32_recursive(body, *b"mstt");
    if let Some(code) = mstt
        && code != 200
    {
        return Err(AppleStoreError::Store(format!(
            "{label} returned DMAP status {code}{}",
            dmap::format_body_snippet(body)
        )));
    }
    let server_revision = dmap::parse_u32_recursive(body, *b"musr").unwrap_or(0);
    let update_required = dmap::parse_u32_recursive(body, *b"mupr").is_some_and(|v| v != 0);
    let added_daap_id = dmap::parse_u32_recursive(body, *b"miid").unwrap_or(0);
    let playlist_global_id = dmap::parse_str_recursive(body, *b"ajPG")
        .or_else(|| dmap::parse_str_recursive(body, *b"aePG"))
        .unwrap_or_default();
    Ok(DaapMutationResult {
        server_revision,
        update_required,
        added_daap_id,
        playlist_global_id,
    })
}

fn resolve_container_daap_id(
    daap: &DaapSession,
    db_id: u32,
    revision: u32,
    playlist_global_id: &str,
    playlist_name: &str,
) -> Result<u32, AppleStoreError> {
    let body = fetch_containers_raw(daap, db_id, revision, 0)?;
    let (containers, _) = parse_containers_response(&body);
    let target_gid = playlist_global_id.trim();
    let target_name = playlist_name.trim();

    if !target_gid.is_empty()
        && let Some(c) = containers.iter().find(|c| {
            !c.is_base_playlist
                && (c.universal_library_id.eq_ignore_ascii_case(target_gid)
                    || c.global_id.eq_ignore_ascii_case(target_gid)
                    || format!("daap.pl.{}", c.daap_id).eq_ignore_ascii_case(target_gid))
        })
        && c.daap_id > 0
    {
        return Ok(c.daap_id);
    }
    if !target_name.is_empty()
        && let Some(c) = containers
            .iter()
            .find(|c| !c.is_base_playlist && c.name.eq_ignore_ascii_case(target_name))
        && c.daap_id > 0
    {
        return Ok(c.daap_id);
    }
    Err(AppleStoreError::Store(format!(
        "DAAP container not found for playlist '{target_gid}' ('{target_name}')"
    )))
}

fn resolve_item_daap_ids(
    daap: &DaapSession,
    db_id: u32,
    revision: u32,
    id: &str,
) -> Result<Vec<u32>, AppleStoreError> {
    let target = id.trim();
    if target.is_empty() {
        return Ok(Vec::new());
    }
    let (items, _) = fetch_items_all(daap, db_id, revision, 0)?;
    let numeric = target.parse::<u64>().ok();
    let mut matched = Vec::new();
    for t in &items {
        if t.daap_id == 0 {
            continue;
        }
        let is_match = (!t.universal_library_id.is_empty() && t.universal_library_id == target)
            || (!t.cloud_album_id.is_empty() && t.cloud_album_id == target)
            || numeric.is_some_and(|n| {
                n > 0 && (t.subscription_adam_id == n || t.adam_id == n || u64::from(t.daap_id) == n)
            });
        if is_match {
            matched.push(t.daap_id);
        }
    }
    Ok(matched)
}

pub(crate) fn build_add_to_library_dmap(revision: u32, target: &DaapAddTarget) -> Vec<u8> {
    let (mikd, mida_inner) = match target {
        DaapAddTarget::AdamId {
            adam_id,
            is_container,
        } => {
            let mut inner = Vec::with_capacity(16);
            dmap::push_atom(&mut inner, b"aeAi", &adam_id.to_be_bytes());
            (if *is_container { 1u8 } else { 2u8 }, inner)
        }
        DaapAddTarget::PlaylistGlobalId(gid) => {
            let mut inner = Vec::with_capacity(8 + gid.len());
            dmap::push_atom(&mut inner, b"ajPG", gid.trim().as_bytes());
            (1u8, inner)
        }
        DaapAddTarget::CloudId {
            cloud_id,
            is_container,
        } => {
            let mut inner = Vec::with_capacity(12);
            dmap::push_atom(&mut inner, b"miid", &cloud_id.to_be_bytes());
            (if *is_container { 1u8 } else { 2u8 }, inner)
        }
    };

    let mut ajca = Vec::with_capacity(32 + mida_inner.len());
    dmap::push_atom(&mut ajca, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut ajca, b"mikd", &[mikd]);
    dmap::push_atom(&mut ajca, b"mida", &mida_inner);

    let mut out = Vec::with_capacity(8 + ajca.len());
    dmap::push_atom(&mut out, b"ajCA", &ajca);
    out
}

pub(crate) fn build_bulk_delete_dmap(is_container: bool, daap_ids: &[u32]) -> Vec<u8> {
    let mut mida = Vec::with_capacity(daap_ids.len() * 12);
    for &id in daap_ids {
        dmap::push_atom(&mut mida, b"miid", &id.to_be_bytes());
    }

    let mut mebr = Vec::with_capacity(32 + mida.len());
    if !is_container {
        dmap::push_atom(&mut mebr, b"ajDM", &1u32.to_be_bytes());
    }
    dmap::push_atom(&mut mebr, b"mikd", &[if is_container { 1u8 } else { 2u8 }]);
    dmap::push_atom(&mut mebr, b"mida", &mida);

    let mut out = Vec::with_capacity(8 + mebr.len());
    dmap::push_atom(&mut out, b"mebr", &mebr);
    out
}

pub(crate) fn build_add_favorite_dmap(
    revision: u32,
    timestamp: u32,
    store_or_global_ids: &[&str],
) -> Vec<u8> {
    let mut mlcl = Vec::new();
    for id in store_or_global_ids {
        let trimmed = id.trim();
        if trimmed.is_empty() {
            continue;
        }
        let mut mlit = Vec::with_capacity(24 + trimmed.len());
        dmap::push_atom(&mut mlit, b"aelr", &timestamp.to_be_bytes());
        dmap::push_atom(&mut mlit, b"ajCI", trimmed.as_bytes());
        dmap::push_atom(&mut mlcl, b"mlit", &mlit);
    }

    let mut ajaf = Vec::with_capacity(32 + mlcl.len());
    dmap::push_atom(&mut ajaf, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut ajaf, b"mstc", &timestamp.to_be_bytes());
    dmap::push_atom(&mut ajaf, b"mlcl", &mlcl);

    let mut out = Vec::with_capacity(8 + ajaf.len());
    dmap::push_atom(&mut out, b"ajAf", &ajaf);
    out
}

pub(crate) fn build_set_liked_state_dmap(
    is_container: bool,
    revision: u32,
    timestamp: u32,
    daap_id: u32,
    liked_state: u8,
) -> Vec<u8> {
    let mut mlit = Vec::with_capacity(24);
    dmap::push_atom(&mut mlit, b"miid", &daap_id.to_be_bytes());
    dmap::push_atom(&mut mlit, b"aels", &[liked_state]);

    let mut mlcl = Vec::with_capacity(8 + mlit.len());
    dmap::push_atom(&mut mlcl, b"mlit", &mlit);

    let mut mebs = Vec::with_capacity(40 + mlcl.len());
    dmap::push_atom(&mut mebs, b"mikd", &[if is_container { 1u8 } else { 2u8 }]);
    dmap::push_atom(&mut mebs, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut mebs, b"mstc", &timestamp.to_be_bytes());
    dmap::push_atom(&mut mebs, b"mlcl", &mlcl);

    let mut out = Vec::with_capacity(8 + mebs.len());
    dmap::push_atom(&mut out, b"mebs", &mebs);
    out
}

pub(crate) fn build_create_playlist_dmap(
    revision: u32,
    name: &str,
    description: &str,
    adam_ids: &[u64],
) -> Vec<u8> {
    let mut mlit = Vec::with_capacity(32 + name.len() + description.len() + adam_ids.len() * 16);
    dmap::push_atom(&mut mlit, b"minm", name.as_bytes());
    dmap::push_atom(&mut mlit, b"aePK", &[0u8]);
    if !description.is_empty() {
        dmap::push_atom(&mut mlit, b"aeDN", description.as_bytes());
    }
    if !adam_ids.is_empty() {
        let mut mida = Vec::with_capacity(adam_ids.len() * 16);
        for &adam_id in adam_ids {
            if adam_id > 0 {
                dmap::push_atom(&mut mida, b"aeAi", &adam_id.to_be_bytes());
            }
        }
        if !mida.is_empty() {
            dmap::push_atom(&mut mlit, b"mida", &mida);
        }
    }

    let mut mlcl = Vec::with_capacity(8 + mlit.len());
    dmap::push_atom(&mut mlcl, b"mlit", &mlit);

    let mut meba = Vec::with_capacity(24 + mlcl.len());
    dmap::push_atom(&mut meba, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut meba, b"mikd", &[1u8]);
    dmap::push_atom(&mut meba, b"mlcl", &mlcl);

    let mut out = Vec::with_capacity(8 + meba.len());
    dmap::push_atom(&mut out, b"meba", &meba);
    out
}

pub(crate) fn build_add_store_items_to_playlist_dmap(revision: u32, adam_ids: &[u64]) -> Vec<u8> {
    let mut mida = Vec::with_capacity(adam_ids.len() * 16);
    for &adam_id in adam_ids {
        if adam_id > 0 {
            dmap::push_atom(&mut mida, b"aeAi", &adam_id.to_be_bytes());
        }
    }

    let mut ajca = Vec::with_capacity(24 + mida.len());
    dmap::push_atom(&mut ajca, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut ajca, b"mikd", &[2u8]);
    dmap::push_atom(&mut ajca, b"mida", &mida);

    let mut out = Vec::with_capacity(8 + ajca.len());
    dmap::push_atom(&mut out, b"ajCA", &ajca);
    out
}

pub(crate) fn build_bulk_edit_playlist_tracks_dmap(
    revision: u32,
    container_id: u32,
    items: &[DaapPlaylistTrackRef],
) -> Vec<u8> {
    let mut mida = Vec::with_capacity(items.len() * 16);
    for item in items {
        match *item {
            DaapPlaylistTrackRef::DaapId(id) if id > 0 => {
                dmap::push_atom(&mut mida, b"miid", &id.to_be_bytes());
            }
            DaapPlaylistTrackRef::AdamId(id) if id > 0 => {
                dmap::push_atom(&mut mida, b"aeAi", &id.to_be_bytes());
            }
            _ => {}
        }
    }

    let mut mlit = Vec::with_capacity(24 + mida.len());
    dmap::push_atom(&mut mlit, b"miid", &container_id.to_be_bytes());
    dmap::push_atom(&mut mlit, b"mida", &mida);

    let mut mlcl = Vec::with_capacity(8 + mlit.len());
    dmap::push_atom(&mut mlcl, b"mlit", &mlit);

    let mut mebs = Vec::with_capacity(24 + mlcl.len());
    dmap::push_atom(&mut mebs, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut mebs, b"mikd", &[1u8]);
    dmap::push_atom(&mut mebs, b"mlcl", &mlcl);

    let mut out = Vec::with_capacity(8 + mebs.len());
    dmap::push_atom(&mut out, b"mebs", &mebs);
    out
}

pub(crate) fn build_update_playlist_metadata_dmap(
    revision: u32,
    timestamp: u32,
    container_id: u32,
    new_name: Option<&str>,
    new_description: Option<&str>,
) -> Vec<u8> {
    let mut mlit = Vec::with_capacity(64);
    dmap::push_atom(&mut mlit, b"miid", &container_id.to_be_bytes());
    if let Some(name) = new_name {
        dmap::push_atom(&mut mlit, b"minm", name.as_bytes());
    }
    if let Some(desc) = new_description {
        dmap::push_atom(&mut mlit, b"aeDN", desc.as_bytes());
    }

    let mut mlcl = Vec::with_capacity(8 + mlit.len());
    dmap::push_atom(&mut mlcl, b"mlit", &mlit);

    let mut mebs = Vec::with_capacity(40 + mlcl.len());
    dmap::push_atom(&mut mebs, b"mikd", &[1u8]);
    dmap::push_atom(&mut mebs, b"musr", &revision.to_be_bytes());
    dmap::push_atom(&mut mebs, b"mstc", &timestamp.to_be_bytes());
    dmap::push_atom(&mut mebs, b"mlcl", &mlcl);

    let mut out = Vec::with_capacity(8 + mebs.len());
    dmap::push_atom(&mut out, b"mebs", &mebs);
    out
}

pub(crate) fn add_to_library(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    target: &DaapAddTarget,
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let url = format!(
        "{}/databases/{db_id}/cloud-add?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_add_to_library_dmap(revision, target);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP cloud-add")
}

pub(crate) fn delete_from_library(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    kind: &str,
    id: &str,
    daap_id_hints: &[u32],
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let is_container = kind.contains("playlist") || id.starts_with("p.") || id.starts_with("pl.");

    let target_ids: Vec<u32> = if !daap_id_hints.is_empty() {
        daap_id_hints.iter().copied().filter(|&x| x > 0).collect()
    } else if is_container {
        vec![resolve_container_daap_id(&daap, db_id, revision, id, "")?]
    } else {
        resolve_item_daap_ids(&daap, db_id, revision, id)?
    };

    if target_ids.is_empty() {
        return Err(AppleStoreError::Store(format!(
            "DAAP delete could not resolve '{id}' ({kind}) to any cloud item id"
        )));
    }

    let url = format!(
        "{}/databases/{db_id}/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_bulk_delete_dmap(is_container, &target_ids);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP bulk-delete")
}

pub(crate) fn add_favorite(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    store_or_global_id: &str,
) -> Result<DaapMutationResult, AppleStoreError> {
    let trimmed = store_or_global_id.trim();
    if trimmed.is_empty() {
        return Err(AppleStoreError::Store("DAAP add-favorite requires an id".into()));
    }
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let url = format!(
        "{}/databases/{db_id}/add-favorite?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_add_favorite_dmap(revision, unix_timestamp_u32(), &[trimmed]);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP add-favorite")
}

pub(crate) fn set_item_liked_state(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    item_ref: &str,
    daap_id_hint: Option<u32>,
    liked_state: u8,
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let target_id = match daap_id_hint.filter(|&id| id > 0) {
        Some(id) => id,
        None => resolve_item_daap_ids(&daap, db_id, revision, item_ref)?
            .into_iter()
            .next()
            .ok_or_else(|| {
                AppleStoreError::Store(format!(
                    "DAAP item not found in cloud library for '{item_ref}'"
                ))
            })?,
    };
    let url = format!(
        "{}/databases/{db_id}/items/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_set_liked_state_dmap(
        false,
        revision,
        unix_timestamp_u32(),
        target_id,
        liked_state,
    );
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP items/edit")
}

pub(crate) fn set_playlist_liked_state(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    playlist_global_id: &str,
    playlist_name: &str,
    liked_state: u8,
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let container_id =
        resolve_container_daap_id(&daap, db_id, revision, playlist_global_id, playlist_name)?;
    let url = format!(
        "{}/databases/{db_id}/containers/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_set_liked_state_dmap(
        true,
        revision,
        unix_timestamp_u32(),
        container_id,
        liked_state,
    );
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP containers/edit")
}

pub(crate) fn create_playlist(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    name: &str,
    description: &str,
    adam_ids: &[u64],
) -> Result<DaapMutationResult, AppleStoreError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(AppleStoreError::Store("Playlist name is required".into()));
    }
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let url = format!(
        "{}/databases/{db_id}/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_create_playlist_dmap(revision, trimmed, description, adam_ids);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP bulk-add-playlist")
}

pub(crate) fn add_tracks_to_playlist(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    playlist_global_id: &str,
    playlist_name: &str,
    adam_ids: &[u64],
) -> Result<DaapMutationResult, AppleStoreError> {
    if adam_ids.is_empty() {
        return Err(AppleStoreError::Store(
            "No numeric adam IDs to add to playlist".into(),
        ));
    }
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let container_id =
        resolve_container_daap_id(&daap, db_id, revision, playlist_global_id, playlist_name)?;
    let url = format!(
        "{}/databases/{db_id}/containers/{container_id}/cloud-add?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_add_store_items_to_playlist_dmap(revision, adam_ids);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP container cloud-add")
}

pub(crate) fn edit_playlist_tracks(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    playlist_global_id: &str,
    playlist_name: &str,
    items: &[DaapPlaylistTrackRef],
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let container_id =
        resolve_container_daap_id(&daap, db_id, revision, playlist_global_id, playlist_name)?;
    let url = format!(
        "{}/databases/{db_id}/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_bulk_edit_playlist_tracks_dmap(revision, container_id, items);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP bulk-edit-playlist")
}

pub(crate) fn update_playlist_metadata(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    playlist_global_id: &str,
    old_name: &str,
    new_name: Option<&str>,
    new_description: Option<&str>,
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let container_id =
        resolve_container_daap_id(&daap, db_id, revision, playlist_global_id, old_name)?;
    let url = format!(
        "{}/databases/{db_id}/containers/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_update_playlist_metadata_dmap(
        revision,
        unix_timestamp_u32(),
        container_id,
        new_name,
        new_description,
    );
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP containers/edit metadata")
}

pub(crate) fn delete_playlist(
    client: *mut aauth_client,
    session: *mut aauth_store_session,
    playlist_global_id: &str,
    playlist_name: &str,
) -> Result<DaapMutationResult, AppleStoreError> {
    let (daap, db_id, revision) = open_session_and_db(client, session)?;
    let container_id =
        resolve_container_daap_id(&daap, db_id, revision, playlist_global_id, playlist_name)?;
    let url = format!(
        "{}/databases/{db_id}/edit?session-id={}",
        daap.base_url(),
        daap.session_id()
    );
    let payload = build_bulk_delete_dmap(true, &[container_id]);
    let (status, body) = daap.post_dmap_raw(&url, &payload)?;
    parse_mutation_response(status, &body, "DAAP delete-playlist")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn atom(tag: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut out = Vec::with_capacity(8 + payload.len());
        dmap::push_atom(&mut out, tag, payload);
        out
    }

    #[test]
    fn encodes_cloud_add_for_song_and_playlist() {
        let song_dmap = build_add_to_library_dmap(
            42,
            &DaapAddTarget::AdamId {
                adam_id: 1440857780,
                is_container: false,
            },
        );
        assert_eq!(&song_dmap[..4], b"ajCA");
        assert_eq!(dmap::parse_u32_recursive(&song_dmap, *b"musr"), Some(42));
        assert!(song_dmap.windows(4).any(|w| w == b"aeAi"));

        let pl_dmap =
            build_add_to_library_dmap(42, &DaapAddTarget::PlaylistGlobalId("pl.u-abc".into()));
        assert_eq!(&pl_dmap[..4], b"ajCA");
        assert_eq!(
            dmap::parse_str_recursive(&pl_dmap, *b"ajPG").as_deref(),
            Some("pl.u-abc")
        );
    }

    #[test]
    fn encodes_bulk_delete_for_items_and_containers() {
        let item_del = build_bulk_delete_dmap(false, &[101, 202]);
        assert_eq!(&item_del[..4], b"mebr");
        assert_eq!(dmap::parse_u32_recursive(&item_del, *b"ajDM"), Some(1));
        assert_eq!(dmap::parse_u32_recursive(&item_del, *b"miid"), Some(101));

        let pl_del = build_bulk_delete_dmap(true, &[7]);
        assert_eq!(&pl_del[..4], b"mebr");
        assert_eq!(dmap::parse_u32_recursive(&pl_del, *b"ajDM"), None);
        assert_eq!(dmap::parse_u32_recursive(&pl_del, *b"miid"), Some(7));
    }

    #[test]
    fn encodes_add_favorite_and_liked_state() {
        let fav = build_add_favorite_dmap(10, 1_700_000_000, &["1440857780"]);
        assert_eq!(&fav[..4], b"ajAf");
        assert_eq!(dmap::parse_u32_recursive(&fav, *b"musr"), Some(10));
        assert_eq!(
            dmap::parse_str_recursive(&fav, *b"ajCI").as_deref(),
            Some("1440857780")
        );

        let liked = build_set_liked_state_dmap(false, 10, 1_700_000_000, 55, 2);
        assert_eq!(&liked[..4], b"mebs");
        assert_eq!(dmap::parse_u32_recursive(&liked, *b"miid"), Some(55));
        assert!(liked.windows(4).any(|w| w == b"aels"));
    }

    #[test]
    fn encodes_playlist_create_and_edit_dmap() {
        let created = build_create_playlist_dmap(5, "Late Night", "Chill", &[111, 222]);
        assert_eq!(&created[..4], b"meba");
        assert_eq!(
            dmap::parse_str_recursive(&created, *b"minm").as_deref(),
            Some("Late Night")
        );
        assert_eq!(
            dmap::parse_str_recursive(&created, *b"aeDN").as_deref(),
            Some("Chill")
        );

        let edited = build_bulk_edit_playlist_tracks_dmap(
            6,
            99,
            &[
                DaapPlaylistTrackRef::DaapId(12),
                DaapPlaylistTrackRef::AdamId(333),
            ],
        );
        assert_eq!(&edited[..4], b"mebs");
        assert_eq!(dmap::parse_u32_recursive(&edited, *b"miid"), Some(99));
        assert!(edited.windows(4).any(|w| w == b"aeAi"));
    }

    #[test]
    fn parses_mutation_response() {
        let mut inner = Vec::new();
        inner.extend_from_slice(&atom(b"mstt", &200u32.to_be_bytes()));
        inner.extend_from_slice(&atom(b"musr", &77u32.to_be_bytes()));
        inner.extend_from_slice(&atom(b"mupr", &1u32.to_be_bytes()));
        inner.extend_from_slice(&atom(b"miid", &501u32.to_be_bytes()));
        let resp = atom(b"ajca", &inner);

        let parsed = parse_mutation_response(200, &resp, "test").unwrap();
        assert_eq!(parsed.server_revision, 77);
        assert!(parsed.update_required);
        assert_eq!(parsed.added_daap_id, 501);
    }
}
