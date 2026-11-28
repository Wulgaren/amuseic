# AMuseic

[![License: Apache-2.0](https://img.shields.io/badge/License-Apache--2.0-blue.svg)](LICENSE)
![macOS 13+](https://img.shields.io/badge/macOS-13%2B-lightgrey)
![Linux](https://img.shields.io/badge/Linux-build%20helper-lightgrey)

A native Apple Music desktop client built with Rust and Qt 6, with synchronized lyrics and **Sing Mode**, which reduces vocals in the playing track so you can sing along.

![AMuseic banner](docs/amuseic-image.png)

> **Unofficial:** AMuseic is an independent project, not affiliated with, endorsed by or sponsored by Apple Inc. Apple Music requires an Apple account and, for playback, an active subscription.
>
> **Terms of Service warning:** Using AMuseic may violate Apple's Terms of Service, including the Apple Media Services Terms and Conditions. Your Apple account could be restricted or suspended. You use it at your own risk, and the maintainers accept no responsibility for any consequences.
>
> **Limitation:** Lossless and Dolby Atmos (E-AC-3) playback is unavailable due to DRM restrictions. The quality selectors exist in the UI but only AAC works.

## Features

**Sing Mode and lyrics**
- Vocal reduction with an HTDemucs model; choose an ONNX compute backend, or Apple Neural Engine on macOS. The model is downloaded and cached on first setup.
- Timed lyrics with word highlighting, seek-by-lyric, translations, offline romanization and fullscreen view.
- Optional external lyrics providers with local caching.

**Browse and manage**
- Home, New and Radio pages, charts, and item details.
- Catalog and library search, with suggestions and recent searches.
- Library songs, albums, artists, music videos and Made for You.
- Playlists, pins, favorites, Suggest Less, radio stations, sharing links and social profiles.

**Playback**
- Standard transport controls, Up Next queue management, autoplay and history.
- Ten-band equalizer, Sound Check, gapless playback and crossfade.
- Mini-player, fullscreen player, video player and desktop media controls.

**Customization**
- Light, dark or automatic appearance, accent colors, ambient artwork tint, and contrast and motion settings.
- 40 bundled interface locales, plus Apple Music storefront and language selection.

See the [feature guides](docs/index.md) for details.

## Installation

No prebuilt releases are published yet. Build from source.

**Requirements**
- Rust and Cargo (2024 edition)
- Qt 6.7+ (6.12 Recommended) with Qt Quick/QML, Qt Multimedia and Qt Shader Tools
- Qt 6 `qmake` (`qmake6` on many systems), `qsb` and a C++ compiler

```sh
./build.sh doctor           # check that tools are detected
./build.sh build --release
./build.sh bundle --release # macOS app bundle (macOS only)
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

**Which platforms are supported?** macOS and Linux (via `build.sh`). Windows isn't documented.

More help: [FAQ](docs/faq.md) and [troubleshooting](docs/troubleshooting.md).

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) and the [known issues](ISSUES.md) first.

## License

[Apache License 2.0](LICENSE)

## Acknowledgments

Built with Rust, Qt 6/QML and the crates in the Cargo manifests. Sing Mode uses an HTDemucs model; verify its attribution and redistribution terms before redistributing model files. Apple Music and related marks belong to Apple Inc.