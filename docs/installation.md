# Installation

## Prebuilt downloads

Prebuilt desktop bundles are published on the repository's **GitHub Releases** page for:

- **macOS (arm64)**: `AMuseic-macos-arm64.zip`
- **macOS (Intel x86_64)**: `AMuseic-macos-x86_64.zip`
- **Linux (x86_64)**: `AMuseic-linux-x86_64.AppImage`, `AMuseic-linux-x86_64.deb`, `AMuseic-linux-x86_64.rpm`, `AMuseic-linux-x86_64.flatpak`, `AMuseic-linux-x86_64.tar.gz`
- **Linux (arm64 / aarch64)**: `AMuseic-linux-aarch64.AppImage`, `AMuseic-linux-aarch64.deb`, `AMuseic-linux-aarch64.rpm`, `AMuseic-linux-aarch64.flatpak`, `AMuseic-linux-aarch64.tar.gz`
- **Windows (x64)**: `AMuseic-windows-x64.zip`
- **Windows (arm64)**: `AMuseic-windows-arm64.zip`

Tagged releases (`v*`) are published when the workspace version increases, and a rolling `nightly` prerelease is updated from `main`. Only download binaries from the official repository releases.

## Build from source

Build and bundling helpers are provided for macOS and Linux (`./build.sh`) and Windows (`.\build.ps1`).

### Common requirements

- **Rust & Cargo** with Rust 2024 edition support (`rustup`).
- **Qt 6.7 or later** (**Qt 6.12** recommended; CI builds against Qt 6.12.0) with:
  - Qt Quick / QML
  - Qt Multimedia
  - Qt SVG
  - Qt Shader Tools (`qsb`)
- Qt 6 `qmake` (`qmake6` on many systems) and `qsb`.
- A **C++17** compiler (Xcode Command Line Tools on macOS, Clang or GCC on Linux, MSVC / Visual Studio Build Tools on Windows).
- Platform WebView runtime/headers for `amuseic-auth-helper`:
  - **macOS**: built-in `WKWebView`.
  - **Windows**: Microsoft Edge WebView2 Runtime (pre-installed on Windows 11 and updated Windows 10).
  - **Linux**: `webkit2gtk-4.1` development headers (`libwebkit2gtk-4.1-dev` / `webkit2gtk4.1-devel` / `webkit2gtk-4.1`).

---

### macOS

Supports macOS 13+ on **Apple Silicon (`arm64`)** and **Intel (`x86_64`)**.

1. **Install prerequisites:**
   ```sh
   xcode-select --install
   brew install qt
   ```
   Alternatively, install Qt 6.12 via the Qt Online Installer or `aqtinstall`:
   ```sh
   python3 -m pip install aqtinstall
   python3 -m aqt install-qt mac desktop 6.12.0 clang_64 -m qtmultimedia qtshadertools
   ```
2. **Verify tools and build:**
   ```sh
   ./build.sh doctor
   ./build.sh build --release
   ```
   If Qt is installed outside Homebrew's default prefix, set `QMAKE` and `QSB_PATH`:
   ```sh
   QMAKE=/path/to/Qt/6.12.0/macos/bin/qmake QSB_PATH=/path/to/Qt/6.12.0/macos/bin/qsb ./build.sh build --release
   ```
3. **Intel (`x86_64-apple-darwin`) note:**
   Building natively on Intel macOS or cross-compiling from Apple Silicon (`CARGO_BUILD_TARGET=x86_64-apple-darwin`) requires an ONNX Runtime `1.23.2` macOS `x86_64` dylib for Sing Mode:
   ```sh
   export ORT_LIB_LOCATION=/path/to/onnxruntime-osx-x86_64-1.23.2/lib
   export ORT_PREFER_DYNAMIC_LINK=1
   ```
   `scripts/bundle-macos.sh` automatically copies `libonnxruntime*.dylib` into the `.app` bundle and rewrites `@rpath` before running `macdeployqt`.
4. **Run or bundle:**
   ```sh
   ./build.sh run
   ./build.sh bundle --release
   ```
   Bundling assembles `target/AMuseic.app` (containing both `Contents/MacOS/AMuseic` and `Contents/MacOS/amuseic-auth-helper`). Launch it with:
   ```sh
   open target/AMuseic.app
   ```

---

### Linux

Supports **x86_64** and **aarch64 (arm64)**.

1. **Install system libraries and Qt 6:**

   **Ubuntu / Debian:**
   ```sh
   sudo apt update
   sudo apt install -y \
     build-essential clang lld pkg-config \
     libasound2-dev libdbus-1-dev libsecret-1-dev \
     libgtk-3-dev libwebkit2gtk-4.1-dev \
     libgl1-mesa-dev libxkbcommon-dev libvulkan-dev \
     libxcb-cursor0 libxcb-xinerama0 \
     qt6-base-dev qt6-declarative-dev qt6-multimedia-dev \
     qt6-svg-dev qt6-shader-baker 'qml6-module-*'
   ```

   **Fedora:**
   ```sh
   sudo dnf install -y \
     gcc-c++ clang lld pkgconf-pkg-config \
     alsa-lib-devel dbus-devel libsecret-devel \
     gtk3-devel webkit2gtk4.1-devel \
     mesa-libGL-devel libxkbcommon-devel vulkan-loader-devel \
     qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtmultimedia-devel \
     qt6-qtsvg-devel qt6-qtshadertools-devel
   ```

   **Arch Linux:**
   ```sh
   sudo pacman -S --needed \
     base-devel clang lld pkgconf \
     alsa-lib dbus libsecret gtk3 webkit2gtk-4.1 \
     mesa libxkbcommon vulkan-icd-loader \
     qt6-base qt6-declarative qt6-multimedia qt6-svg qt6-shadertools
   ```

   **Installing Qt 6.12 with `aqtinstall` (recommended on Ubuntu 22.04/24.04 or older distros):**
   If your distribution ships Qt older than 6.7 (or you want to match CI's Qt 6.12.0), install the non-Qt system libraries above, then install Qt via `aqtinstall`:
   ```sh
   # x86_64
   python3 -m pip install aqtinstall
   python3 -m aqt install-qt linux desktop 6.12.0 linux_gcc_64 -m qtmultimedia qtshadertools -O "$HOME/Qt"
   export QT_DIR="$HOME/Qt/6.12.0/gcc_64"

   # aarch64 (arm64)
   # python3 -m aqt install-qt linux_arm64 desktop 6.12.0 linux_gcc_arm64 -m qtmultimedia qtshadertools -O "$HOME/Qt"
   # export QT_DIR="$HOME/Qt/6.12.0/gcc_arm64"

   export QMAKE="$QT_DIR/bin/qmake"
   export QSB_PATH="$QT_DIR/bin/qsb"
   export QT_PLUGIN_PATH="$QT_DIR/plugins"
   export QML2_IMPORT_PATH="$QT_DIR/qml"
   export LD_LIBRARY_PATH="$QT_DIR/lib:${LD_LIBRARY_PATH:-}"
   ```
   CI compiles C++ shims with Clang on Linux (`export CC=clang CXX=clang++`).

2. **Verify tools, build, and run:**
   ```sh
   ./build.sh doctor
   ./build.sh build --release
   ./build.sh run
   ```

3. **Create a distributable bundle (`AppDir`, `.AppImage`, `.tar.gz`, `.deb`, `.rpm`, `.flatpak`):**
   ```sh
   ./build.sh bundle --release
   ```
   Assembles `target/Amuseic.AppDir` containing `usr/bin/AMuseic`, `usr/bin/amuseic-auth-helper`, the desktop entry, icon, and `AppRun`, and creates `target/AMuseic-linux-<arch>.tar.gz`. When `linuxdeploy` (with `linuxdeploy-plugin-qt`) or `appimagetool` is installed, it populates Qt runtime libraries into `AppDir` and produces `target/AMuseic-linux-<arch>.AppImage`. When `nfpm` is installed, it builds `target/AMuseic-linux-<arch>.deb` and `target/AMuseic-linux-<arch>.rpm` from `bundle/linux/nfpm.yaml`. When `flatpak` and `flatpak-builder` are installed (with `org.gnome.Platform//48` and `org.gnome.Sdk//48`), it builds `target/AMuseic-linux-<arch>.flatpak` from `bundle/linux/com.amuseic.app.yml`.

---

### Windows

Supports **x64** and **arm64**.

1. **Install prerequisites:**
   - **Visual Studio 2022** (or Build Tools for Visual Studio 2022) with the **Desktop development with C++** workload (and the ARM64 C++ build tools if targeting `arm64`).
   - **Rust** (`rustup`, MSVC toolchain).
   - **Qt 6.7+** (**6.12** recommended) with the `msvc2022_64` (or `msvc2022_arm64`) kit plus **Qt Multimedia**, **Qt SVG**, and **Qt Shader Tools**, via the Qt Online Installer or `aqtinstall`:
     ```powershell
     # x64
     python -m pip install aqtinstall
     python -m aqt install-qt windows desktop 6.12.0 win64_msvc2022_64 -m qtmultimedia qtshadertools -O C:\Qt

     # arm64
     # python -m aqt install-qt windows_arm64 desktop 6.12.0 win64_msvc2022_arm64 -m qtmultimedia qtshadertools -O C:\Qt
     ```
   - **Microsoft Edge WebView2 Runtime** (pre-installed on Windows 11 and updated Windows 10).

2. **Open Developer PowerShell for VS 2022** (so `cl.exe`, `link.exe`, and `rc.exe` are on `PATH`), point to Qt if not auto-detected, and build:
   ```powershell
   $env:QT_DIR   = "C:\Qt\6.12.0\msvc2022_64"
   $env:QMAKE    = "$env:QT_DIR\bin\qmake.exe"
   $env:QSB_PATH = "$env:QT_DIR\bin\qsb.exe"

   .\build.ps1 doctor
   .\build.ps1 build --release
   ```

3. **Run or create a portable bundle:**
   ```powershell
   .\build.ps1 run
   .\build.ps1 bundle --release
   ```
   `bundle` assembles `target\AMuseic-windows\` with `AMuseic.exe`, `amuseic-auth-helper.exe`, Qt 6 runtime DLLs/QML modules via `windeployqt.exe`, and companion ONNX Runtime / DirectML / WebView2Loader DLLs when present, plus a portable archive at `target\AMuseic-windows.zip`.

---

## Build, test and check commands

```sh
./build.sh test
./build.sh check
```

```powershell
.\build.ps1 test
.\build.ps1 check
```

`run` builds `amuseic-auth-helper` before launching `AMuseic`. The `test` helper selects the core, API, lyrics, MusicKit, and playback crates. The `check` helper checks the app and auth helper; its optional `qmllint` step is not comprehensive and currently ignores lint errors. See [Contributing](../CONTRIBUTING.md) for targeted Cargo commands.
