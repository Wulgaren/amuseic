#!/usr/bin/env bash
set -euo pipefail

# Amuseic build helper for macOS and Linux.
# Auto-discovers Rust and Qt 6 (qmake6) so contributors can build, test, run,
# and bundle the app without manually hunting for Qt paths.

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${ROOT_DIR}"

export CARGO_INCREMENTAL=0

PROFILE="debug"
CMD="build"
EXTRA_ARGS=()

# ---------------------------------------------------------------------------
# Output helpers
# ---------------------------------------------------------------------------
if [[ -t 1 ]]; then
    BOLD=$'\033[1m'
    GREEN=$'\033[32m'
    YELLOW=$'\033[33m'
    RED=$'\033[31m'
    CYAN=$'\033[36m'
    RESET=$'\033[0m'
else
    BOLD="" GREEN="" YELLOW="" RED="" CYAN="" RESET=""
fi

info()  { printf "%s==>%s %s\n" "${CYAN}${BOLD}" "${RESET}" "$*"; }
ok()    { printf "%s[ok]%s %s\n" "${GREEN}${BOLD}" "${RESET}" "$*"; }
warn()  { printf "%s[warn]%s %s\n" "${YELLOW}${BOLD}" "${RESET}" "$*" >&2; }
die()   { printf "%s[error]%s %s\n" "${RED}${BOLD}" "${RESET}" "$*" >&2; exit 1; }

usage() {
    cat <<EOF
${BOLD}Amuseic Build Helper${RESET}

Usage:
  ./build.sh [command] [options] [-- <app-args>...]

Commands:
  build       Build amuseic-app and amuseic-auth-helper (default)
  run         Build and launch amuseic-app
  test        Run unit tests across all Rust workspace crates
  check       Run cargo check (and qmllint if installed)
  bundle      Build a distributable app bundle (macOS .app via scripts/bundle-macos.sh)
  doctor      Verify Rust, Qt 6 (qmake6), and C++ toolchain prerequisites
  help        Show this help message

Options:
  --release   Build with --release optimizations
  --debug     Build with debug profile (default)
  -h, --help  Show this help message

Environment:
  QMAKE       Override path to Qt 6 qmake6 (auto-detected if unset)

Examples:
  ./build.sh doctor
  ./build.sh build --release
  ./build.sh run
  ./build.sh test
  ./build.sh bundle --release
EOF
}

# ---------------------------------------------------------------------------
# Argument parsing
# ---------------------------------------------------------------------------
while [[ $# -gt 0 ]]; do
    case "$1" in
        build|run|test|check|bundle|doctor|help)
            CMD="$1"
            shift
            ;;
        --release)
            PROFILE="release"
            shift
            ;;
        --debug)
            PROFILE="debug"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        --)
            shift
            EXTRA_ARGS+=("$@")
            break
            ;;
        *)
            EXTRA_ARGS+=("$1")
            shift
            ;;
    esac
done

if [[ "${CMD}" == "help" ]]; then
    usage
    exit 0
fi

# ---------------------------------------------------------------------------
# Toolchain discovery
# ---------------------------------------------------------------------------
OS_NAME="$(uname -s)"

find_qmake6() {
    if [[ -n "${QMAKE:-}" ]]; then
        if [[ -x "${QMAKE}" ]]; then
            echo "${QMAKE}"
            return 0
        fi
        die "QMAKE is set to '${QMAKE}', but it is not executable."
    fi

    local candidates=(
        "$(command -v qmake6 2>/dev/null || true)"
        "/opt/homebrew/opt/qt/bin/qmake6"
        "/opt/homebrew/opt/qt@6/bin/qmake6"
        "/usr/local/opt/qt/bin/qmake6"
        "/usr/local/opt/qt@6/bin/qmake6"
        "/usr/lib/qt6/bin/qmake"
        "/usr/lib/x86_64-linux-gnu/qt6/bin/qmake"
        "/usr/lib/aarch64-linux-gnu/qt6/bin/qmake"
        "/usr/bin/qmake6"
        "/usr/bin/qmake-qt6"
    )

    # Also check common Qt Online Installer locations in $HOME/Qt
    if [[ -d "${HOME}/Qt" ]]; then
        while IFS= read -r p; do
            candidates+=("$p")
        done < <(find "${HOME}/Qt" -maxdepth 4 -type f \( -name "qmake6" -o -name "qmake" \) 2>/dev/null | sort -r)
    fi

    for c in "${candidates[@]}"; do
        [[ -n "${c}" && -x "${c}" ]] || continue
        if "${c}" --version 2>/dev/null | grep -qE "Qt version 6\."; then
            echo "${c}"
            return 0
        fi
    done

    # Fallback: check if `qmake` on PATH is Qt 6
    local qmake_path
    qmake_path="$(command -v qmake 2>/dev/null || true)"
    if [[ -n "${qmake_path}" ]] && "${qmake_path}" --version 2>/dev/null | grep -qE "Qt version 6\."; then
        echo "${qmake_path}"
        return 0
    fi

    return 1
}

print_qt_install_hint() {
    echo "" >&2
    echo "Qt 6 (qmake6) was not found. Install Qt 6 for your platform:" >&2
    case "${OS_NAME}" in
        Darwin)
            echo "  brew install qt" >&2
            ;;
        Linux)
            echo "  Ubuntu/Debian: sudo apt install qt6-base-dev qt6-declarative-dev qt6-multimedia-dev qt6-svg-dev qml6-module-*" >&2
            echo "  Fedora:        sudo dnf install qt6-qtbase-devel qt6-qtdeclarative-devel qt6-qtmultimedia-devel qt6-qtsvg-devel" >&2
            echo "  Arch:          sudo pacman -S qt6-base qt6-declarative qt6-multimedia qt6-svg" >&2
            ;;
    esac
    echo "Or set QMAKE=/path/to/qmake6 and re-run." >&2
}

require_rust() {
    command -v cargo >/dev/null 2>&1 || die "cargo not found. Install Rust via https://rustup.rs"
    command -v rustc >/dev/null 2>&1 || die "rustc not found. Install Rust via https://rustup.rs"
}

require_qt() {
    local found
    if ! found="$(find_qmake6)"; then
        print_qt_install_hint
        exit 1
    fi
    export QMAKE="${found}"
}

cargo_profile_flag() {
    if [[ "${PROFILE}" == "release" ]]; then
        echo "--release"
    fi
}

# ---------------------------------------------------------------------------
# Commands
# ---------------------------------------------------------------------------
cmd_doctor() {
    info "Checking Amuseic build prerequisites (${OS_NAME})..."

    if command -v rustc >/dev/null 2>&1; then
        ok "rustc: $(rustc --version)"
    else
        warn "rustc not found (install from https://rustup.rs)"
    fi

    if command -v cargo >/dev/null 2>&1; then
        ok "cargo: $(cargo --version)"
    else
        warn "cargo not found"
    fi

    if qm="$(find_qmake6 2>/dev/null)"; then
        local qver
        qver="$("${qm}" --version | tr '\n' ' ' | sed 's/  */ /g')"
        ok "Qt 6 qmake: ${qm} (${qver})"
    else
        warn "Qt 6 qmake6 not found"
        print_qt_install_hint
    fi

    if command -v clang++ >/dev/null 2>&1; then
        ok "C++ compiler: $(clang++ --version | head -n 1)"
    elif command -v g++ >/dev/null 2>&1; then
        ok "C++ compiler: $(g++ --version | head -n 1)"
    else
        warn "No C++ compiler (clang++ or g++) found"
    fi

    if command -v qmllint >/dev/null 2>&1; then
        ok "qmllint: $(command -v qmllint)"
    else
        warn "qmllint not found (optional, used by ./build.sh check)"
    fi
}

cmd_test() {
    require_rust
    info "Running workspace unit tests..."
    cargo test -p amuseic-core -p amuseic-api -p amuseic-lyrics -p amuseic-musickit -p amuseic-playback ${EXTRA_ARGS[@]+"${EXTRA_ARGS[@]}"}
    ok "All workspace unit tests passed."
}

cmd_check() {
    require_rust
    require_qt
    info "Running cargo check (QMAKE=${QMAKE})..."
    cargo check -p amuseic-app -p amuseic-auth-helper
    if command -v qmllint >/dev/null 2>&1; then
        info "Running qmllint on QML files..."
        qmllint crates/amuseic-app/qml/Main.qml crates/amuseic-app/qml/pages/*.qml crates/amuseic-app/qml/components/*.qml || true
    fi
    ok "Check completed."
}

cmd_build() {
    require_rust
    require_qt
    local flag
    flag="$(cargo_profile_flag)"
    info "Building Amuseic (${PROFILE}, QMAKE=${QMAKE})..."
    # shellcheck disable=SC2086
    cargo build ${flag} -p amuseic-app -p amuseic-auth-helper ${EXTRA_ARGS[@]+"${EXTRA_ARGS[@]}"}
    ok "Build succeeded -> target/${PROFILE}/Amuseic"
}

cmd_run() {
    require_rust
    require_qt
    local flag
    flag="$(cargo_profile_flag)"
    info "Building auth helper and running Amuseic (${PROFILE}, QMAKE=${QMAKE})..."
    # shellcheck disable=SC2086
    cargo build ${flag} -p amuseic-auth-helper
    # shellcheck disable=SC2086
    cargo run ${flag} -p amuseic-app -- ${EXTRA_ARGS[@]+"${EXTRA_ARGS[@]}"}
}

cmd_bundle() {
    require_rust
    require_qt
    if [[ "${OS_NAME}" == "Darwin" ]]; then
        local flag
        flag="$(cargo_profile_flag)"
        info "Building amuseic-auth-helper (${PROFILE})..."
        # shellcheck disable=SC2086
        cargo build ${flag} -p amuseic-auth-helper
        info "Running scripts/bundle-macos.sh (${PROFILE})..."
        bash "${ROOT_DIR}/scripts/bundle-macos.sh" "${PROFILE}"
    else
        die "App bundling is currently automated for macOS only. On Linux, use './build.sh build --release'."
    fi
}

case "${CMD}" in
    doctor) cmd_doctor ;;
    test)   cmd_test ;;
    check)  cmd_check ;;
    build)  cmd_build ;;
    run)    cmd_run ;;
    bundle) cmd_bundle ;;
esac
