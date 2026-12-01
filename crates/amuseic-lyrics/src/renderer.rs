//! Common abstraction and registry for selectable lyrics renderers in AMuseic.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum LyricsRendererKind {
    YouLyPlus,
    #[default]
    YourLyrics,
}

impl LyricsRendererKind {
    pub const ALL: &'static [Self] = &[Self::YourLyrics, Self::YouLyPlus];

    pub const fn id(self) -> &'static str {
        match self {
            Self::YouLyPlus => "youly",
            Self::YourLyrics => "yourLyrics",
        }
    }

    pub const fn display_name(self) -> &'static str {
        match self {
            Self::YouLyPlus => "YouLyPlus",
            Self::YourLyrics => "yourLyrics",
        }
    }

    pub fn from_id(id: &str) -> Self {
        match id.trim() {
            "youly" | "youlyplus" | "YouLyPlus" => Self::YouLyPlus,
            _ => Self::YourLyrics,
        }
    }
}

/// Unified interface implemented by every lyrics renderer engine in `amuseic-lyrics`.
pub trait LyricsRenderer {
    fn kind(&self) -> LyricsRendererKind;

    /// Load a serialized lyrics payload and return the assembled view JSON.
    fn load_lyrics_json(&mut self, json: &str) -> Option<String>;

    /// Invalidate cached layout/fill metrics (e.g. after resize or font change).
    fn invalidate_layout(&mut self);

    /// Apply a user timing offset in milliseconds and return the clamped/applied value.
    fn set_user_offset_ms(&mut self, offset_ms: f64) -> f64;

    /// Currently active user timing offset in milliseconds.
    fn user_offset_ms(&self) -> f64;
}

impl LyricsRenderer for crate::youly::frame_engine::YouLyFrameEngine {
    fn kind(&self) -> LyricsRendererKind {
        LyricsRendererKind::YouLyPlus
    }

    fn load_lyrics_json(&mut self, json: &str) -> Option<String> {
        crate::youly::frame_engine::YouLyFrameEngine::load_lyrics_json(self, json)
            .map(|res| res.assembled_json)
    }

    fn invalidate_layout(&mut self) {
        crate::youly::frame_engine::YouLyFrameEngine::invalidate_layout(self);
    }

    fn set_user_offset_ms(&mut self, offset_ms: f64) -> f64 {
        crate::youly::frame_engine::YouLyFrameEngine::set_user_offset_ms(self, offset_ms)
    }

    fn user_offset_ms(&self) -> f64 {
        crate::youly::frame_engine::YouLyFrameEngine::user_offset_ms(self)
    }
}
