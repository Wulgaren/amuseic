pub mod external;
pub mod parser;
#[cfg(feature = "qt")]
pub mod qt_bridge;
pub mod sync;
pub mod timestamp;
pub mod youly;

pub use parser::{
    BackgroundVocal, LyricLine, LyricVerse, LyricWord, LyricsParseError, LyricsTiming,
    ParseOptions, ParsedLyrics, parse_lyrics, parse_lyrics_with_options,
};
pub use sync::{LyricDisplayTelemetry, LyricDisplayTracker, LyricsSyncEngine, SyncState};
pub use timestamp::parse_ttml_timestamp_ms;
pub use youly::romanizer as romanize;

pub fn crate_name() -> &'static str {
    "amuseic-lyrics"
}

#[cfg(feature = "qt")]
#[inline(never)]
pub fn init_qt_module() {
    std::hint::black_box(std::any::type_name::<qt_bridge::YouLyRendererBridgeRust>());
}
