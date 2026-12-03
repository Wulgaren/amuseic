pub mod external;
pub mod parser;
#[cfg(feature = "qt")]
pub mod qt_bridge;
pub mod renderer;
pub mod sync;
pub mod timestamp;
pub mod youly;
pub mod yourlyrics;
#[cfg(feature = "qt")]
pub mod yourlyrics_qt_bridge;

pub use parser::{
    BackgroundVocal, LyricLine, LyricVerse, LyricWord, LyricsParseError, LyricsTiming,
    ParseOptions, ParsedLyrics, parse_lyrics, parse_lyrics_with_options,
};
pub use sync::{LyricDisplayTelemetry, LyricDisplayTracker, LyricsSyncEngine, SyncState};
pub use timestamp::parse_ttml_timestamp_ms;
pub use renderer::{LyricsRenderer, LyricsRendererKind};
pub use youly::romanizer as romanize;

pub fn crate_name() -> &'static str {
    "amuseic-lyrics"
}

#[cfg(feature = "qt")]
unsafe extern "C" {
    fn amuseic_lyrics_register_rhi_qml_types();
}

#[cfg(feature = "qt")]
#[inline(never)]
pub fn init_qt_module() {
    static REGISTER_RHI: std::sync::Once = std::sync::Once::new();
    REGISTER_RHI.call_once(|| unsafe {
        amuseic_lyrics_register_rhi_qml_types();
    });
    std::hint::black_box(std::any::type_name::<qt_bridge::YouLyRendererBridgeRust>());
    std::hint::black_box(std::any::type_name::<
        yourlyrics_qt_bridge::YourLyricsRendererBridgeRust,
    >());
}
