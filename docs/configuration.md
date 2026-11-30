# Configuration and local data

## Settings file

AMuseic saves interface and playback preferences as JSON:

| Platform | Settings location |
|---|---|
| macOS | `~/Library/Application Support/amuseic/settings.json` |
| Other platforms with `XDG_CONFIG_HOME` set | `$XDG_CONFIG_HOME/amuseic/settings.json` |
| Other platforms otherwise | `~/.config/amuseic/settings.json` |

Settings include appearance, lyrics, audio quality, Sing Mode backend,
equalizer, transitions, language, accessibility preferences and integration
settings. They are updated automatically by the app. You normally do not need
to edit this file by hand. Back it up before manual changes.

## Credentials

AMuseic uses the platform keychain when available. Its encrypted fallback
credential file is `~/.config/amuseic/credentials.enc`. Do not copy, publish or
attach this file to a bug report.

## Cache

Artwork uses the app's cache and can be cleared from Settings → Advanced.
External lyrics are cached for a limited time. The Sing Mode model is stored
in the app's cache and can be removed from its settings.

## Wrapper integration

Connect AMuseic to the Android Apple Music Client Wrapper in Settings →
Integrations. Enter the wrapper base URL (the default service listens on
`http://127.0.0.1:12340`); AMuseic requests its `/key` endpoint. Leave the field
blank to use `AMUSEIC_WRAPPER_URL`. Existing `AMUSEIC_TEMARI_SERVER` and
`TEMARI_SERVER` environment settings remain supported as fallbacks.

## Build-tool overrides

These variables are for building or development, not ordinary listening:

| Variable | Purpose |
|---|---|
| `QMAKE` | Select the Qt 6 `qmake` executable used by the build helper. |
| `QSB_PATH` | Select the Qt Shader Baker executable used by the app build. |
| `AMUSEIC_SING_MODEL` | Register a local Sing Mode model when starting the app. The `--sing-model PATH` and `--sing-model=PATH` arguments are also recognized. |
| `AMUSEIC_MOCK_AUTH` | Enable the app's mock-auth state for development/testing. |
| `AMUSEIC_NO_KEYCHAIN` | Disable keychain use and use credential fallback storage. |
| `AMUSEIC_USE_KEYCHAIN` | Explicitly opt in to keychain use. |

Avoid changing keychain variables unless you understand where credentials will
be stored. A local model path must refer to a model file or a compiled
`.mlmodelc` directory supported by the selected backend.
