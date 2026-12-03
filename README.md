# AMuseic

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-lightgrey)
![Linux x86_64](https://img.shields.io/badge/Linux-x86__64-lightgrey)
![Windows x64](https://img.shields.io/badge/Windows-x64-lightgrey)

A native Apple Music desktop client built with Rust and Qt 6, with synchronized lyrics and **Sing Mode**, which reduces vocals in the playing track so you can sing along.

![AMuseic banner](docs/amuseic-image.png)

> **Unofficial:** AMuseic is an independent project, not affiliated with, endorsed by or sponsored by Apple Inc. Apple Music requires an Apple account and, for playback, an active subscription.
>
> **Terms of Service warning:** Using AMuseic may violate Apple's Terms of Service, including the Apple Media Services Terms and Conditions. Your Apple account could be restricted or suspended. You use it at your own risk, and the maintainers accept no responsibility for any consequences.
>
> **Limitation:** Lossless playback is requiring [Apple Music Android Wrapper](https://github.com/SyngUp/wrapper) due lacks of DRM for web API. To connect this client to the Wrapper, go to Settings -> Integration

## Features

**Sing Mode & Lyrics**
- Vocal reduction with selectable **HTDemucs** (Studio) and **UVR-MDX-NET** (Fast) models, using an ONNX compute backend (CPU/GPU) or Apple Neural Engine (CoreML) on macOS. Models are downloaded and cached on first setup.
- Word-by-word synchronized lyrics with selectable **YouLyPlus** (Android style) and **yourLyrics** (Apple/iOS style) renderers and dynamic artwork background.
- Optional external lyrics providers with local caching, plus offline romanization and external translation/romanization via Google Translate, Gemini AI, OpenRouter, or DeepL.

**Browse and manage**
- Home, New and Radio pages, charts, **Concerts**, and item details (including multi-disc separators and clickable related artists).
- Catalog and library search, with suggestions and recent searches.
- Library songs, albums, artists, music videos, Made for You, and **Downloaded** tracks for offline playback.
- Playlists (create, edit metadata/artwork, reorder and manage tracks), pins, favorites, Suggest Less, radio stations, sharing links and social profiles.

**Playback & Casting**
- Standard transport controls, Up Next queue management, autoplay and history.
- Lossless, Hi-Res Lossless, Dolby Atmos, and Dolby Passthrough (AC-3 / E-AC-3) support, plus ten-band equalizer, Sound Check, gapless playback and crossfade.
- **Cast** to **Google Cast (Chromecast)**, **AirPlay**, and **DLNA / UPnP** speakers and TVs from the player bar.
- Mini-player, fullscreen player, video player, encrypted song caching, and desktop media controls.

**Customization & Integrations**
- **Discord Rich Presence** with customizable status formatting and **Last.fm** scrobbling, plus **Apple Music Android Wrapper** integration in Settings → Integrations.
- Light, dark or automatic appearance, accent colors, ambient artwork tint, animated artwork caching, and contrast and motion settings.
- 40 bundled interface locales, plus Apple Music storefront and language selection.

See the [feature guides](docs/index.md) for details.

## Installation

### Prebuilt downloads

Prebuilt desktop bundles for **macOS (arm64, x86_64)**, **Linux (x86_64, aarch64)**, and **Windows (x64, arm64)** are published via GitHub Releases:

- **Stable releases** (`v*` tags): `AMuseic-macos-arm64.zip`, `AMuseic-macos-x86_64.zip`, `AMuseic-linux-x86_64.tar.gz`, `AMuseic-linux-aarch64.tar.gz`, `AMuseic-windows-x64.zip`, `AMuseic-windows-arm64.zip`
- **Nightly prereleases** (`nightly` tag, built from `main`): rolling builds for testing latest changes

### Build from source

**Requirements**
- Rust and Cargo (2024 edition)
- Qt 6.7+ (6.12 Recommended) with Qt Quick/QML, Qt Multimedia, Qt SVG, and Qt Shader Tools
- Qt 6 `qmake` (`qmake6` on many systems), `qsb`, and a C++17 compiler

**macOS / Linux:**
```sh
./build.sh doctor           # check that tools are detected
./build.sh build --release
./build.sh bundle --release # macOS .app or Linux AppDir/AppImage/tar.gz
```

**Windows (PowerShell):**
```powershell
.\build.ps1 doctor          # check that tools are detected
.\build.ps1 build --release
.\build.ps1 bundle --release # portable Windows folder and .zip
```

If the tools aren't on `PATH`, set `QMAKE=/path/to/qmake6` or `QSB_PATH=/path/to/qsb`. Distribution-specific package names are listed in [`build.sh`](build.sh). See [Installation](docs/installation.md) for more.

## Quick start

1. Run `./build.sh run`.
2. Click **Sign In** and authorize in the sign-in window (or import a Media User Token manually).
3. Start playback, then open **Lyrics** or **Up Next** from the player controls.
4. For Sing Mode, go to Settings → Playback, enable it, wait for model setup, then lower the vocal level from the lyrics view.

Availability, audio quality and features can vary by account, storefront, device and content.

## Keyboard shortcuts

| Action | Shortcut |
|---|---|
| Play / pause | `Space` |
| Seek back / forward (10 s) | `Left` / `Right` |
| Volume down / up (5%) | `Down` / `Up` |
| Mute | `M` |
| Lyrics | `L` |
| Up Next | `Q` |
| Fullscreen player | `F` |
| Focus search | System Find shortcut |
| Back / forward | `Alt+Left` / `Alt+Right` or `Ctrl+[` / `Ctrl+]` |
| Close topmost panel | `Escape` |

macOS menus add more, including `⌘1`–`⌘5` for Home/New/Radio/Library/Search and `⌘N` for a new playlist.

## FAQ

**Is Sing Mode a karaoke catalog?** No. It processes the current track to reduce vocals and doesn't guarantee complete removal.

**Which platforms are supported?** macOS (arm64), Linux (x86_64), and Windows (x64). Build and bundle helpers are provided for macOS/Linux (`build.sh`) and Windows (`build.ps1`).

More help: [FAQ](docs/faq.md) and [troubleshooting](docs/troubleshooting.md).

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [known issues](ISSUES.md) first.

## License

[Apache License 2.0](LICENSE)

## Acknowledgments

Built with Rust, Qt 6/QML and the crates in the Cargo manifests. Sing Mode uses an HTDemucs model; verify its attribution and redistribution terms before redistributing model files. Apple Music and related marks belong to Apple Inc.