pub mod constants;
pub mod engine;
pub mod fill;
pub mod spring;
pub mod text_classify;
pub mod timeline;

pub use engine::YourLyricsEngine;

use crate::renderer::{LyricsRenderer, LyricsRendererKind};

impl LyricsRenderer for YourLyricsEngine {
    fn kind(&self) -> LyricsRendererKind {
        LyricsRendererKind::YourLyrics
    }

    fn load_lyrics_json(&mut self, json: &str) -> Option<String> {
        YourLyricsEngine::load_lyrics_json(self, json)
    }

    fn invalidate_layout(&mut self) {
        YourLyricsEngine::invalidate_layout(self);
    }

    fn set_user_offset_ms(&mut self, offset_ms: f64) -> f64 {
        YourLyricsEngine::set_user_offset_ms(self, offset_ms)
    }

    fn user_offset_ms(&self) -> f64 {
        YourLyricsEngine::user_offset_ms(self)
    }
}
