#!/usr/bin/env bash
set -euo pipefail

# Builds a Linux AppDir bundle containing Amuseic, amuseic-auth-helper,
# desktop entry, and icon. If linuxdeploy (+ linuxdeploy-plugin-qt) or
# appimagetool is available, also produces target/Amuseic.AppImage; otherwise
# creates a portable tarball at target/Amuseic-linux.tar.gz.

PROFILE="${1:-release}"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
APPDIR="${ROOT_DIR}/target/Amuseic.AppDir"
DESKTOP_SRC="${ROOT_DIR}/bundle/linux/com.amuseic.app.desktop"
ICON_SVG_SRC="${ROOT_DIR}/bundle/macos/app-icon.svg"
ICON_PNG_SRC="${ROOT_DIR}/bundle/linux/com.amuseic.app.png"

echo "==> Building amuseic-app and amuseic-auth-helper (${PROFILE})..."
if [[ "${PROFILE}" == "release" ]]; then
    cargo build --release -p amuseic-app -p amuseic-auth-helper
    BIN_DIR="${ROOT_DIR}/target/release"
else
    cargo build -p amuseic-app -p amuseic-auth-helper
    BIN_DIR="${ROOT_DIR}/target/debug"
fi

BIN_PATH="${BIN_DIR}/AMuseic"
HELPER_BIN_PATH="${BIN_DIR}/amuseic-auth-helper"

if [[ ! -f "${BIN_PATH}" ]]; then
    echo "Error: expected main binary at ${BIN_PATH}" >&2
    exit 1
fi
if [[ ! -f "${HELPER_BIN_PATH}" ]]; then
    echo "Error: expected auth helper binary at ${HELPER_BIN_PATH}" >&2
    exit 1
fi

echo "==> Assembling ${APPDIR}..."
rm -rf "${APPDIR}"
mkdir -p \
    "${APPDIR}/usr/bin" \
    "${APPDIR}/usr/share/applications" \
    "${APPDIR}/usr/share/icons/hicolor/scalable/apps" \
    "${APPDIR}/usr/share/icons/hicolor/512x512/apps"

cp "${BIN_PATH}" "${APPDIR}/usr/bin/AMuseic"
cp "${HELPER_BIN_PATH}" "${APPDIR}/usr/bin/amuseic-auth-helper"
chmod +x "${APPDIR}/usr/bin/AMuseic" "${APPDIR}/usr/bin/amuseic-auth-helper"

cp "${DESKTOP_SRC}" "${APPDIR}/usr/share/applications/com.amuseic.app.desktop"
cp "${DESKTOP_SRC}" "${APPDIR}/com.amuseic.app.desktop"

if [[ -f "${ICON_SVG_SRC}" ]]; then
    cp "${ICON_SVG_SRC}" "${APPDIR}/usr/share/icons/hicolor/scalable/apps/com.amuseic.app.svg"
    cp "${ICON_SVG_SRC}" "${APPDIR}/com.amuseic.app.svg"
fi
if [[ -f "${ICON_PNG_SRC}" ]]; then
    cp "${ICON_PNG_SRC}" "${APPDIR}/usr/share/icons/hicolor/512x512/apps/com.amuseic.app.png"
    cp "${ICON_PNG_SRC}" "${APPDIR}/com.amuseic.app.png"
    ln -sf "com.amuseic.app.png" "${APPDIR}/.DirIcon"
elif [[ -f "${ICON_SVG_SRC}" ]]; then
    ln -sf "com.amuseic.app.svg" "${APPDIR}/.DirIcon"
fi

cat <<'EOF' > "${APPDIR}/AppRun"
#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
export PATH="${HERE}/usr/bin:${PATH}"
export XDG_DATA_DIRS="${HERE}/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "${HERE}/usr/bin/AMuseic" "$@"
EOF
chmod +x "${APPDIR}/AppRun"

if command -v linuxdeploy >/dev/null 2>&1; then
    echo "==> Packaging AppImage with linuxdeploy..."
    export QML_SOURCES_PATHS="${ROOT_DIR}/crates/amuseic-app/qml:${ROOT_DIR}/crates/amuseic-lyrics/qml"
    export EXTRA_QT_PLUGINS="svg;multimedia"
    if [[ -n "${QMAKE:-}" ]]; then
        export QMAKE
    fi
    OUTPUT_APPIMAGE="${ROOT_DIR}/target/AMuseic-x86_64.AppImage"
    if [[ "$(uname -m)" != "x86_64" ]]; then
        OUTPUT_APPIMAGE="${ROOT_DIR}/target/AMuseic-$(uname -m).AppImage"
    fi
    OUTPUT="${OUTPUT_APPIMAGE}" linuxdeploy \
        --appdir "${APPDIR}" \
        --desktop-file "${APPDIR}/usr/share/applications/com.amuseic.app.desktop" \
        --icon-file "${APPDIR}/usr/share/icons/hicolor/512x512/apps/com.amuseic.app.png" \
        --plugin qt \
        --output appimage
    echo "==> Done! AppImage: ${OUTPUT_APPIMAGE}"
elif command -v appimagetool >/dev/null 2>&1; then
    echo "==> Packaging AppImage with appimagetool..."
    OUTPUT_APPIMAGE="${ROOT_DIR}/target/AMuseic-$(uname -m).AppImage"
    appimagetool "${APPDIR}" "${OUTPUT_APPIMAGE}"
    echo "==> Done! AppImage: ${OUTPUT_APPIMAGE}"
else
    TARBALL="${ROOT_DIR}/target/AMuseic-linux-$(uname -m).tar.gz"
    echo "==> Creating portable tarball ${TARBALL}..."
    tar -C "${ROOT_DIR}/target" -czf "${TARBALL}" "Amuseic.AppDir"
    echo "==> Done! Run directly with: \"${APPDIR}/AppRun\""
    echo "    Archive: ${TARBALL}"
    echo "    Tip: Install linuxdeploy + linuxdeploy-plugin-qt (or appimagetool) to produce an AppImage."
fi
