#!/usr/bin/env bash
set -euo pipefail

# Builds a self-contained Linux AppDir bundle containing AMuseic and
# amuseic-auth-helper. Populates Qt libraries/plugins with linuxdeploy when
# available, produces a portable .tar.gz, and builds .AppImage, .deb, and .rpm
# when the corresponding packaging tools are installed.

PROFILE="${1:-release}"
ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
ARCH="$(uname -m)"
APPDIR="${ROOT_DIR}/target/Amuseic.AppDir"
DESKTOP_SRC="${ROOT_DIR}/bundle/linux/com.amuseic.app.desktop"
ICON_SVG_SRC="${ROOT_DIR}/bundle/macos/app-icon.svg"
ICON_PNG_SRC="${ROOT_DIR}/bundle/linux/com.amuseic.app.png"
NFPM_CFG="${ROOT_DIR}/bundle/linux/nfpm.yaml"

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

APPRUN_STAGE="${ROOT_DIR}/target/Amuseic.AppRun"
cat <<'EOF' > "${APPRUN_STAGE}"
#!/usr/bin/env bash
set -euo pipefail
SELF="$(readlink -f "${BASH_SOURCE[0]}")"
HERE="$(cd "$(dirname "${SELF}")" && pwd)"
export PATH="${HERE}/usr/bin:${PATH}"
export XDG_DATA_DIRS="${HERE}/usr/share:${XDG_DATA_DIRS:-/usr/local/share:/usr/share}"
exec "${HERE}/usr/bin/AMuseic" "$@"
EOF
chmod +x "${APPRUN_STAGE}"
cp "${APPRUN_STAGE}" "${APPDIR}/AppRun"

export APPIMAGE_EXTRACT_AND_RUN="${APPIMAGE_EXTRACT_AND_RUN:-1}"
if [[ -n "${QT_DIR:-}" && -d "${QT_DIR}/lib" ]]; then
    export LD_LIBRARY_PATH="${QT_DIR}/lib${LD_LIBRARY_PATH:+:${LD_LIBRARY_PATH}}"
fi

OUTPUT_APPIMAGE="${ROOT_DIR}/target/AMuseic-linux-${ARCH}.AppImage"
if command -v linuxdeploy >/dev/null 2>&1; then
    echo "==> Packaging AppImage with linuxdeploy..."
    export QML_SOURCES_PATHS="${ROOT_DIR}/crates/amuseic-app/qml:${ROOT_DIR}/crates/amuseic-lyrics/qml"
    export EXTRA_QT_PLUGINS="svg;multimedia"
    export NO_STRIP="${NO_STRIP:-1}"
    if [[ -n "${QMAKE:-}" ]]; then
        export QMAKE
    fi
    OUTPUT="${OUTPUT_APPIMAGE}" linuxdeploy \
        --appdir "${APPDIR}" \
        --executable "${APPDIR}/usr/bin/amuseic-auth-helper" \
        --desktop-file "${APPDIR}/usr/share/applications/com.amuseic.app.desktop" \
        --icon-file "${APPDIR}/usr/share/icons/hicolor/512x512/apps/com.amuseic.app.png" \
        --custom-apprun "${APPRUN_STAGE}" \
        --plugin qt \
        --output appimage
    # Ensure AppDir keeps the custom AppRun for tarball/.deb/.rpm packaging.
    cp "${APPRUN_STAGE}" "${APPDIR}/AppRun"
    chmod +x "${APPDIR}/AppRun"
    echo "==> AppImage: ${OUTPUT_APPIMAGE}"
elif command -v appimagetool >/dev/null 2>&1; then
    echo "==> Packaging AppImage with appimagetool..."
    appimagetool "${APPDIR}" "${OUTPUT_APPIMAGE}"
    echo "==> AppImage: ${OUTPUT_APPIMAGE}"
else
    echo "==> Skipping AppImage (install linuxdeploy + linuxdeploy-plugin-qt or appimagetool to enable)."
fi

TARBALL="${ROOT_DIR}/target/AMuseic-linux-${ARCH}.tar.gz"
echo "==> Creating portable tarball ${TARBALL}..."
tar -C "${ROOT_DIR}/target" -czf "${TARBALL}" "Amuseic.AppDir"
echo "==> Tarball: ${TARBALL}"

if command -v nfpm >/dev/null 2>&1; then
    VERSION="$(sed -n '/^\[workspace\.package\]/,/^\[/{s/^version[[:space:]]*=[[:space:]]*"\([^"]*\)"/\1/p;}' "${ROOT_DIR}/Cargo.toml" | head -n 1)"
    if [[ -z "${VERSION}" ]]; then
        echo "Error: could not read workspace version from Cargo.toml" >&2
        exit 1
    fi
    case "${ARCH}" in
        x86_64|amd64)   NFPM_ARCH="amd64" ;;
        aarch64|arm64)  NFPM_ARCH="arm64" ;;
        *)              NFPM_ARCH="${ARCH}" ;;
    esac

    export AMUSEIC_VERSION="${VERSION}"
    export NFPM_ARCH
    export APPDIR_PATH="${APPDIR}"

    DEB_OUT="${ROOT_DIR}/target/AMuseic-linux-${ARCH}.deb"
    RPM_OUT="${ROOT_DIR}/target/AMuseic-linux-${ARCH}.rpm"

    echo "==> Packaging .deb and .rpm with nfpm (${VERSION}, ${NFPM_ARCH})..."
    (cd "${ROOT_DIR}" && nfpm package --config "${NFPM_CFG}" --packager deb --target "${DEB_OUT}")
    (cd "${ROOT_DIR}" && nfpm package --config "${NFPM_CFG}" --packager rpm --target "${RPM_OUT}")
    echo "==> Packages: ${DEB_OUT}, ${RPM_OUT}"
else
    echo "==> Skipping .deb/.rpm (install nfpm to enable)."
fi

if command -v flatpak-builder >/dev/null 2>&1 && command -v flatpak >/dev/null 2>&1; then
    FLATPAK_WORK="${ROOT_DIR}/target/flatpak"
    FLATPAK_STAGE="${FLATPAK_WORK}/stage"
    FLATPAK_BUILD="${FLATPAK_WORK}/build"
    FLATPAK_REPO="${FLATPAK_WORK}/repo"
    FLATPAK_OUT="${ROOT_DIR}/target/AMuseic-linux-${ARCH}.flatpak"

    echo "==> Packaging Flatpak bundle (${FLATPAK_OUT})..."
    rm -rf "${FLATPAK_WORK}"
    mkdir -p "${FLATPAK_STAGE}" "${FLATPAK_REPO}"
    cp "${ROOT_DIR}/bundle/linux/com.amuseic.app.yml" "${FLATPAK_WORK}/com.amuseic.app.yml"
    cp -a "${APPDIR}" "${FLATPAK_STAGE}/AppDir"
    cp "${DESKTOP_SRC}" "${FLATPAK_STAGE}/com.amuseic.app.desktop"
    cp "${ICON_PNG_SRC}" "${FLATPAK_STAGE}/com.amuseic.app.png"
    cp "${ICON_SVG_SRC}" "${FLATPAK_STAGE}/app-icon.svg"
    cp "${ROOT_DIR}/bundle/linux/com.amuseic.app.metainfo.xml" "${FLATPAK_STAGE}/com.amuseic.app.metainfo.xml"

    flatpak-builder \
        --user \
        --force-clean \
        --disable-rofiles-fuse \
        --repo="${FLATPAK_REPO}" \
        "${FLATPAK_BUILD}" \
        "${FLATPAK_WORK}/com.amuseic.app.yml"
    flatpak build-bundle "${FLATPAK_REPO}" "${FLATPAK_OUT}" com.amuseic.app
    echo "==> Flatpak: ${FLATPAK_OUT}"
else
    echo "==> Skipping .flatpak (install flatpak and flatpak-builder to enable)."
fi

echo "==> Done! Run directly with: \"${APPDIR}/AppRun\""
