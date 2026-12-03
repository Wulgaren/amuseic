# Installation

## Prebuilt downloads

Prebuilt desktop bundles are published on the repository's **GitHub Releases** page for:

- **macOS (arm64)**: `AMuseic-macos-arm64.zip`
- **macOS (Intel x86_64)**: `AMuseic-macos-x86_64.zip`
- **Linux (x86_64)**: `AMuseic-linux-x86_64.tar.gz`
- **Linux (arm64 / aarch64)**: `AMuseic-linux-aarch64.tar.gz`
- **Windows (x64)**: `AMuseic-windows-x64.zip`
- **Windows (arm64)**: `AMuseic-windows-arm64.zip`

Tagged releases are published when the workspace version increases, and a rolling `nightly` prerelease is updated from `main`. Only download binaries from the official repository releases.

## Build from source

Build and bundling helpers are provided for macOS, Linux (`./build.sh`), and
Windows (`.\build.ps1`).

### Requirements

- Rust and Cargo with support for the Rust 2024 edition.
- Qt 6.7 or later with Qt Quick/QML, Qt Multimedia, Qt SVG, and Qt Shader Tools.
- Qt 6 `qmake` (`qmake6` on many systems) and `qsb`.
- A C++17 compiler (Xcode CLT on macOS, GCC/Clang on Linux, MSVC/Visual Studio Build Tools on Windows).
- Platform WebView runtime/headers for `amuseic-auth-helper`:
  - **macOS**: built-in WKWebView.
  - **Windows**: Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and updated Windows 10).
  - **Linux**: `webkit2gtk-4.1` development headers (`libwebkit2gtk-4.1-dev` / `webkit2gtk4.1-devel` / `webkit2gtk-4.1`).

On macOS, install Qt 6 using Homebrew or the Qt installer. On Linux, install
Qt 6 and WebKitGTK development packages for your distribution:

```text
Ubuntu/Debian: qt6-base-dev qt6-declarative-dev qt6-multimedia-dev
               qt6-svg-dev qt6-shader-baker qml6-module-* libwebkit2gtk-4.1-dev
Fedora:        qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtmultimedia-devel
               qt6-qtsvg-devel qt6-qtshadertools-devel webkit2gtk4.1-devel
Arch:          qt6-base qt6-declarative qt6-multimedia qt6-svg
               qt6-shadertools webkit2gtk-4.1
```

On Windows, install Qt 6.7+ (MSVC 2022 64-bit) with Qt Multimedia, Qt SVG, and
Qt Shader Tools, and run `.\build.ps1` from a **Developer PowerShell for VS**
prompt (or ensure `cl.exe` is on `PATH`).

### Check prerequisites and build

On macOS / Linux:

```sh
./build.sh doctor
./build.sh build
./build.sh build --release
```

On Windows (PowerShell):

```powershell
.\build.ps1 doctor
.\build.ps1 build
.\build.ps1 build --release
```

If Qt tools are not detected automatically, point the helper to them:

```sh
QMAKE=/path/to/qmake6 QSB_PATH=/path/to/qsb ./build.sh build
```

```powershell
$env:QMAKE = "C:\Qt\6.8.2\msvc2022_64\bin\qmake.exe"
.\build.ps1 build --release
```

### Run the app

```sh
./build.sh run
```

```powershell
.\build.ps1 run
```

The helper builds `amuseic-auth-helper` before launching the app.

### Create a distributable bundle

#### macOS (`.app`)

```sh
./build.sh bundle --release
```

Assembles `target/Amuseic.app` (including both `Amuseic` and
`amuseic-auth-helper` inside `Contents/MacOS/`). Open it with:

```sh
open target/Amuseic.app
```

#### Windows (portable directory & `.zip`)

```powershell
.\build.ps1 bundle --release
```

Assembles `target\Amuseic-windows\` with `Amuseic.exe`,
`amuseic-auth-helper.exe`, Qt 6 runtime DLLs/QML modules via `windeployqt.exe`,
and companion ONNX Runtime / DirectML DLLs when present, plus a portable
archive at `target\Amuseic-windows.zip`.

#### Linux (`AppDir`, `.AppImage`, or `.tar.gz`)

```sh
./build.sh bundle --release
```

Assembles `target/Amuseic.AppDir` containing `usr/bin/Amuseic`,
`usr/bin/amuseic-auth-helper`, the desktop entry, icon, and `AppRun`. If
`linuxdeploy` (with `linuxdeploy-plugin-qt`) or `appimagetool` is installed, it
also produces `target/Amuseic-<arch>.AppImage`; otherwise it creates
`target/Amuseic-linux-<arch>.tar.gz`.

## Build, test and check commands

```sh
./build.sh test
./build.sh check
```

```powershell
.\build.ps1 test
.\build.ps1 check
```

The test helper currently selects the core, API, lyrics, MusicKit and playback
crates. The check helper checks the app and auth helper; its optional QML lint
step is not comprehensive and currently ignores lint errors. See
[Contributing](../CONTRIBUTING.md) for targeted Cargo commands.
