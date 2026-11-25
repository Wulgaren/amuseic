# Installation

## Prebuilt downloads

<!-- TODO: Verify and add release page links once distributable binaries are published. -->

This repository does not currently include verified download links or a
published release workflow. Do not download installers from unverified sources.

## Build from source

The provided build helper covers macOS and Linux. The macOS app bundle is the
only automated distributable bundle in the repository.

### Requirements

- Rust and Cargo with support for the Rust 2024 edition.
- Qt 6.7 or later with Qt Quick/QML, Qt Multimedia and Qt Shader Tools.
- Qt 6 `qmake` (`qmake6` on many systems) and `qsb`.
- A C++ compiler.

On macOS, install Qt 6 using Homebrew or the Qt installer. On Linux, install
Qt 6 development packages for your distribution. The build helper includes
these package hints:

```text
Ubuntu/Debian: qt6-base-dev qt6-declarative-dev qt6-multimedia-dev
               qt6-svg-dev qml6-module-*
Fedora:        qt6-qtbase-devel qt6-qtdeclarative-devel
               qt6-qtmultimedia-devel qt6-qtsvg-devel
Arch:          qt6-base qt6-declarative qt6-multimedia qt6-svg
```

The app's build script invokes Qt Shader Baker; install the Shader Tools
component for Qt 6.7+ as well. Distribution package names can differ.

### Check prerequisites and build

From the repository root:

```sh
./build.sh doctor
./build.sh build
```

For an optimized build:

```sh
./build.sh build --release
```

If Qt tools are not detected automatically, point the helper to them:

```sh
QMAKE=/path/to/qmake6 QSB_PATH=/path/to/qsb ./build.sh build
```

The helper also accepts `QMAKE` by itself when the `qsb` executable is
discoverable from the Qt installation.

### Run the app

```sh
./build.sh run
```

The helper builds the sign-in helper before launching the app.

### Create a macOS app bundle

```sh
./build.sh bundle --release
```

The bundle is assembled at `target/Amuseic.app`. Open it with:

```sh
open target/Amuseic.app
```

Bundling is automated for macOS only. On Linux, use the built executable; the
repository does not currently define an automated Linux package or installer.

## Build, test and check commands

```sh
./build.sh test
./build.sh check
```

The test helper currently selects the core, API, lyrics, MusicKit and playback
crates. The check helper checks the app and auth helper; its optional QML lint
step is not comprehensive and currently ignores lint errors. See
[Contributing](../CONTRIBUTING.md) for targeted Cargo commands.
