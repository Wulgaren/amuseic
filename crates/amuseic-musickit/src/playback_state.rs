use crate::controller::PersistedPlaybackState;
use crate::library_store::{read_json, write_json_atomic};
use crate::media_item::MediaItem;
use crate::queue::QueueItems;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

/// Saves and restores the player between runs. The position is saved every few seconds, so
/// the queue lives in its own file next to `path` and is only written when it changes.
pub struct PlaybackStateFile {
    path: PathBuf,
    saved_queue: Mutex<Option<(QueueItems, QueueItems)>>,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct SavedQueue {
    items: QueueItems,
    /// Original order of a shuffled queue, as positions in `items`.
    unshuffled_order: Vec<usize>,
    /// Used when the original order is not a rearrangement of `items`.
    unshuffled_items: QueueItems,
}

impl PlaybackStateFile {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            saved_queue: Mutex::new(None),
        }
    }

    fn queue_path(&self) -> PathBuf {
        self.path.with_file_name("playback_queue.json")
    }

    pub fn load(&self) -> Option<PersistedPlaybackState> {
        let mut state: PersistedPlaybackState = read_json(&self.path)?;
        // Versions before the queue file kept the items in the state file.
        if state.items.is_empty()
            && let Some(queue) = read_json::<SavedQueue>(&self.queue_path())
        {
            state.unshuffled_items = queue.unshuffled();
            state.items = queue.items;
        }
        if let Some(current) = state.current_item.clone() {
            let is_current = |item: &Arc<MediaItem>| item.id == current.id;
            state.current_index = state
                .current_index
                .filter(|&index| state.items.get(index).is_some_and(is_current))
                .or_else(|| state.items.iter().position(is_current));
            if let Some(index) = state.current_index {
                Arc::make_mut(&mut state.items)[index] = current;
            }
        }
        Some(state)
    }

    pub fn save(&self, state: &PersistedPlaybackState) -> bool {
        let mut saved_queue = self
            .saved_queue
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let unchanged = saved_queue.as_ref().is_some_and(|(items, unshuffled)| {
            same_tracks(items, &state.items) && same_tracks(unshuffled, &state.unshuffled_items)
        });
        if !unchanged {
            let queue = SavedQueue::new(&state.items, &state.unshuffled_items);
            if !write_json_atomic(&self.queue_path(), &queue) {
                return false;
            }
        }
        *saved_queue = Some((
            Arc::clone(&state.items),
            Arc::clone(&state.unshuffled_items),
        ));
        write_json_atomic(&self.path, state)
    }
}

impl SavedQueue {
    fn new(items: &QueueItems, unshuffled: &QueueItems) -> Self {
        let mut queue = Self {
            items: Arc::clone(items),
            ..Self::default()
        };
        if same_tracks(items, unshuffled) {
            return queue;
        }
        match order_within(items, unshuffled) {
            Some(order) => queue.unshuffled_order = order,
            None => queue.unshuffled_items = Arc::clone(unshuffled),
        }
        queue
    }

    /// Empty when the queue was not shuffled.
    fn unshuffled(&self) -> QueueItems {
        let ordered: Option<Vec<_>> = self
            .unshuffled_order
            .iter()
            .map(|&index| self.items.get(index).cloned())
            .collect();
        match ordered {
            Some(ordered) if !ordered.is_empty() => Arc::new(ordered),
            _ => Arc::clone(&self.unshuffled_items),
        }
    }
}

fn same_tracks(a: &QueueItems, b: &QueueItems) -> bool {
    Arc::ptr_eq(a, b)
        || (a.len() == b.len()
            && a.iter().zip(b.iter()).all(|(a, b)| {
                Arc::ptr_eq(a, b) || (a.id == b.id && a.is_autoplay == b.is_autoplay)
            }))
}

fn order_within(items: &QueueItems, unshuffled: &QueueItems) -> Option<Vec<usize>> {
    if items.len() != unshuffled.len() {
        return None;
    }
    let mut positions: HashMap<&str, VecDeque<usize>> = HashMap::with_capacity(items.len());
    for (index, item) in items.iter().enumerate() {
        positions.entry(&item.id).or_default().push_back(index);
    }
    unshuffled
        .iter()
        .map(|item| positions.get_mut(item.id.as_str())?.pop_front())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};

    struct TempDir(PathBuf);

    impl TempDir {
        fn new() -> Self {
            static NEXT: AtomicU32 = AtomicU32::new(0);
            let dir = std::env::temp_dir().join(format!(
                "amuseic-playback-state-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }

        fn file(&self) -> PlaybackStateFile {
            PlaybackStateFile::new(self.0.join("playback_state.json"))
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn items(ids: &[&str]) -> QueueItems {
        let item = |id: &&str| MediaItem {
            id: (*id).to_owned(),
            title: format!("Title {id}"),
            ..MediaItem::default()
        };
        Arc::new(ids.iter().map(|id| Arc::new(item(id))).collect())
    }

    fn state(queue: &[&str], unshuffled: &[&str], current: usize) -> PersistedPlaybackState {
        let mut state: PersistedPlaybackState = serde_json::from_str("{}").unwrap();
        state.items = items(queue);
        state.unshuffled_items = items(unshuffled);
        state.current_index = Some(current);
        state.current_item = state.items.get(current).cloned();
        state
    }

    fn ids(items: &QueueItems) -> Vec<&str> {
        items.iter().map(|item| item.id.as_str()).collect()
    }

    #[test]
    fn a_shuffled_queue_with_duplicates_survives_a_restart() {
        let dir = TempDir::new();
        let mut saved = state(&["c", "a", "b", "a"], &["a", "a", "b", "c"], 2);
        saved.history = items(&["z"]);
        saved.position_ms = 1234;
        assert!(dir.file().save(&saved));

        let loaded = dir.file().load().unwrap();
        assert_eq!(ids(&loaded.items), ["c", "a", "b", "a"]);
        assert_eq!(ids(&loaded.unshuffled_items), ["a", "a", "b", "c"]);
        assert_eq!(ids(&loaded.history), ["z"]);
        assert_eq!(loaded.current_index, Some(2));
        assert_eq!(loaded.position_ms, 1234);
        assert_eq!(loaded.items, saved.items);
    }

    #[test]
    fn an_original_order_with_other_tracks_is_kept() {
        let dir = TempDir::new();
        assert!(dir.file().save(&state(&["a", "b"], &["a", "b", "c"], 0)));
        let loaded = dir.file().load().unwrap();
        assert_eq!(ids(&loaded.unshuffled_items), ["a", "b", "c"]);
    }

    #[test]
    fn the_queue_file_is_only_written_when_the_queue_changes() {
        let dir = TempDir::new();
        let file = dir.file();
        let mut current = state(&["a", "b"], &["a", "b"], 0);
        assert!(file.save(&current));
        std::fs::remove_file(file.queue_path()).unwrap();

        current.position_ms = 5000;
        Arc::make_mut(&mut Arc::make_mut(&mut current.items)[0]).title = "Resolved".into();
        current.current_item = current.items.first().cloned();
        assert!(file.save(&current));
        assert!(!file.queue_path().exists());

        current.items = items(&["a", "b", "c"]);
        assert!(file.save(&current));
        assert!(file.queue_path().exists());
    }

    #[test]
    fn details_resolved_while_playing_are_restored() {
        let dir = TempDir::new();
        let file = dir.file();
        let mut current = state(&["a", "b"], &["a", "b"], 1);
        assert!(file.save(&current));
        Arc::make_mut(&mut Arc::make_mut(&mut current.items)[1]).title = "Resolved".into();
        current.current_item = current.items.get(1).cloned();
        assert!(file.save(&current));
        assert_eq!(dir.file().load().unwrap().items[1].title, "Resolved");
    }

    #[test]
    fn state_files_from_older_versions_still_load() {
        let dir = TempDir::new();
        let item = |id: &str| serde_json::to_value(&items(&[id])[0]).unwrap();
        let old = serde_json::json!({
            "items": [item("b"), item("a")],
            "unshuffled_items": [item("a"), item("b")],
            "current_index": 1,
        });
        std::fs::write(&dir.file().path, old.to_string()).unwrap();
        let loaded = dir.file().load().unwrap();
        assert_eq!(ids(&loaded.items), ["b", "a"]);
        assert_eq!(ids(&loaded.unshuffled_items), ["a", "b"]);
        assert_eq!(loaded.current_index, Some(1));
    }
}
