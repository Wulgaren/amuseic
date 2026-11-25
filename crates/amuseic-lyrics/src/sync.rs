use crate::parser::{LyricsTiming, ParsedLyrics};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct SyncState {
    pub active_line_index: Option<usize>,
    pub active_word_index: Option<usize>,
    pub active_word_progress: f64,
    pub active_bg_word_index: Option<usize>,
    pub is_instrumental_gap: bool,
}

#[derive(Debug, Clone, Default)]
pub struct LyricsSyncEngine {
    parsed: ParsedLyrics,
}

impl LyricsSyncEngine {
    pub fn new(parsed: ParsedLyrics) -> Self {
        Self { parsed }
    }

    pub fn parsed(&self) -> &ParsedLyrics {
        &self.parsed
    }

    pub fn is_synced(&self) -> bool {
        self.parsed.timing != LyricsTiming::None
            && self.parsed.lines.iter().any(|l| l.end_ms > l.begin_ms)
    }

    pub fn state_at(&self, position_ms: u64) -> SyncState {
        if !self.is_synced() || self.parsed.lines.is_empty() {
            return SyncState::default();
        }

        let lines = &self.parsed.lines;
        let idx_after = lines.partition_point(|l| l.begin_ms <= position_ms);
        if idx_after == 0 {
            return SyncState {
                is_instrumental_gap: true,
                ..Default::default()
            };
        }

        let mut active_idx = None;
        for i in (0..idx_after).rev() {
            if position_ms <= lines[i].end_ms {
                active_idx = Some(i);
                break;
            }
        }

        let Some(line_idx) = active_idx else {
            return SyncState {
                is_instrumental_gap: true,
                ..Default::default()
            };
        };

        let line = &lines[line_idx];
        let mut active_word_index = None;
        let mut active_word_progress = 1.0;

        if self.parsed.timing == LyricsTiming::Word && !line.words.is_empty() {
            let w_after = line.words.partition_point(|w| w.begin_ms <= position_ms);
            if w_after > 0 {
                let wi = w_after - 1;
                active_word_index = Some(wi);
                let w = &line.words[wi];
                if position_ms >= w.end_ms {
                    active_word_progress = 1.0;
                } else if w.end_ms > w.begin_ms {
                    active_word_progress = ((position_ms - w.begin_ms) as f64
                        / (w.end_ms - w.begin_ms) as f64)
                        .clamp(0.0, 1.0);
                }
            }
        }

        let active_bg_word_index = line.bg.as_ref().and_then(|bg| {
            if self.parsed.timing != LyricsTiming::Word || bg.words.is_empty() {
                return None;
            }
            let b_after = bg.words.partition_point(|w| w.begin_ms <= position_ms);
            b_after.checked_sub(1)
        });

        SyncState {
            active_line_index: Some(line_idx),
            active_word_index,
            active_word_progress,
            active_bg_word_index,
            is_instrumental_gap: false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LyricDisplayTelemetry {
    pub lyric_id: String,
    pub language: String,
    pub display_type: String,
    pub display_translation: bool,
    pub display_transliteration: bool,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Default)]
pub struct LyricDisplayTracker {
    active_song_id: Option<String>,
    opened_at_ms: Option<u64>,
    display_translation: bool,
    display_transliteration: bool,
    language: String,
    display_type: String,
}

impl LyricDisplayTracker {
    pub fn start(
        &mut self,
        song_id: &str,
        parsed: &ParsedLyrics,
        display_translation: bool,
        display_transliteration: bool,
        now_ms: u64,
    ) -> LyricDisplayTelemetry {
        let lang = parsed.lang.clone();
        let dtype = parsed.timing.as_display_type().to_owned();
        self.active_song_id = Some(song_id.to_owned());
        self.opened_at_ms = Some(now_ms);
        self.display_translation = display_translation && parsed.has_translations;
        self.display_transliteration = display_transliteration && parsed.has_transliterations;
        self.language = lang.clone();
        self.display_type = dtype.clone();

        LyricDisplayTelemetry {
            lyric_id: song_id.to_owned(),
            language: lang,
            display_type: dtype,
            display_translation: self.display_translation,
            display_transliteration: self.display_transliteration,
            duration_ms: 0,
        }
    }

    pub fn update(
        &mut self,
        display_translation: bool,
        display_transliteration: bool,
        now_ms: u64,
    ) -> Option<LyricDisplayTelemetry> {
        let song_id = self.active_song_id.as_ref()?.clone();
        if self.display_translation == display_translation
            && self.display_transliteration == display_transliteration
        {
            return None;
        }
        self.display_translation = display_translation;
        self.display_transliteration = display_transliteration;
        let elapsed = self
            .opened_at_ms
            .map(|t0| now_ms.saturating_sub(t0))
            .unwrap_or(0);
        Some(LyricDisplayTelemetry {
            lyric_id: song_id,
            language: self.language.clone(),
            display_type: self.display_type.clone(),
            display_translation,
            display_transliteration,
            duration_ms: elapsed,
        })
    }

    pub fn stop(&mut self, now_ms: u64) -> Option<LyricDisplayTelemetry> {
        let song_id = self.active_song_id.take()?;
        let elapsed = self
            .opened_at_ms
            .take()
            .map(|t0| now_ms.saturating_sub(t0))
            .unwrap_or(0);
        Some(LyricDisplayTelemetry {
            lyric_id: song_id,
            language: std::mem::take(&mut self.language),
            display_type: std::mem::take(&mut self.display_type),
            display_translation: self.display_translation,
            display_transliteration: self.display_transliteration,
            duration_ms: elapsed,
        })
    }
}
