# Lyrics

When lyrics are available for the current item, open the Lyrics panel from the
player bar. AMuseic parses timed lyric data and follows playback position,
highlighting the active text. Select a line to seek to its position.
The app keeps the display and system awake while lyrics are open, including in
the fullscreen player.

## Display options

Settings → Lyrics includes:

- **Lyrics Renderer**: Switch between **YouLyPlus** (Android style with dynamic
  artwork background) and **yourLyrics** (Apple devices / iOS style).
- **Text & Reading**: Lyrics text size, fullscreen text size, inactive-line
  blur, relaxed scroll behavior, and romanization emphasis.

## External lyrics

External lookup can be enabled in Settings → Lyrics. You can choose whether to
prefer external results over service-provided lyrics, configure the provider
order, and manage the local lyrics cache. Results and timing depend on the
source, and external services may be unavailable.

## Translation and romanization

Offline romanization is available for supported scripts. You can also configure
external translation and romanization providers in Settings → Lyrics:

- **Translation providers**: Google Translate, Gemini AI, OpenRouter (LLM),
  DeepL, and DeepL (Keyless), with optional target language override.
- **Romanization / transliteration providers**: Offline Romanizer, Google
  Translate, Gemini AI, and OpenRouter (LLM), with selectable target script
  (such as Latin, Japanese Katakana, or Korean Hangul).

## Sing Mode

The lyrics view also exposes the Sing Mode vocal control when the feature is
available. See [Sing Mode](sing-mode.md) for setup and limitations.
