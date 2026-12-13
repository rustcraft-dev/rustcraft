#!/bin/sh
# Installs all that `just play` needs on this machine: the system packages, rustup, and the
# toolchain of rust-toolchain.toml. Run by `just install`; without just, `sh tools/dev/install.sh`
# installs it too. Run again, it installs only what is missing, and asks no password for nothing.
#
# Linux (pacman, apt or dnf), macOS, and Windows through the sh of Git for Windows.
set -eu
cd "$(dirname "$0")/../.."

say() { printf '\n==> %s\n' "$*"; }
warn() { printf 'install: warning: %s\n' "$*" >&2; }
die() { printf 'install: %s\n' "$*" >&2; exit 1; }
has() { command -v "$1" >/dev/null 2>&1; }

# Shows a command, then runs it as root: sudo asks the password itself
as_root() {
    echo "    $*"
    if [ "$(id -u)" = 0 ]; then "$@"
    elif has sudo; then sudo "$@"
    else die "root is needed, and sudo is not installed: run the command above as root"
    fi
}

# The packages among "$@" that are not installed; $1 is the query that succeeds for one that is
missing() {
    query="$1"; shift
    for package in "$@"; do $query "$package" >/dev/null 2>&1 || printf '%s ' "$package"; done
}

arch_packages() {
    packages="base-devel git curl clang mold pkgconf alsa-lib systemd-libs wayland libxkbcommon
        libxkbcommon-x11 fontconfig vulkan-icd-loader vulkan-tools"
    # Arch splits Mesa's Vulkan drivers by vendor. NVIDIA's goes with the kernel: see check_gpu
    for vendor in $(cat /sys/class/drm/card*/device/vendor 2>/dev/null | sort -u); do
        case "$vendor" in
            0x1002) packages="$packages vulkan-radeon" ;;
            0x8086) packages="$packages vulkan-intel" ;;
        esac
    done
    need=$(pacman -T $packages || true)
    # No -y: it would leave a half-upgraded system
    [ -z "$need" ] || as_root pacman -S --needed --noconfirm $need \
        || die "pacman failed; if it found no file (404), upgrade first: sudo pacman -Syu"
}

debian_packages() {
    need=$(missing "dpkg -s" build-essential git curl ca-certificates clang mold pkg-config \
        libasound2-dev libudev-dev libwayland-dev libxkbcommon-dev libxkbcommon-x11-0 \
        libfontconfig1-dev mesa-vulkan-drivers vulkan-tools)
    [ -n "$need" ] || return 0
    as_root apt-get update
    as_root apt-get install -y $need
}

fedora_packages() {
    need=$(missing "rpm -q" gcc gcc-c++ git curl clang mold pkgconf-pkg-config alsa-lib-devel \
        systemd-devel wayland-devel libxkbcommon-devel libxkbcommon-x11 fontconfig-devel \
        mesa-vulkan-drivers vulkan-tools)
    [ -z "$need" ] || as_root dnf install -y $need
}

linux_packages() {
    [ ! -e /run/ostree-booted ] \
        || die "this system is read-only (Silverblue, Bazzite...): run it in a container, \`toolbox enter\` or \`distrobox enter\`"
    if has pacman; then arch_packages
    elif has apt-get; then debian_packages
    elif has dnf; then fedora_packages
    else die "no pacman, apt nor dnf here. Install clang, mold, pkg-config and the headers of alsa, libudev, wayland, xkbcommon and fontconfig, then rustup"
    fi
}

# The game needs a Vulkan driver; a missing one is said here rather than by a crash of the game
check_gpu() {
    vulkaninfo --summary 2>/dev/null | grep deviceName | grep -qv llvmpipe && return 0
    warn "no graphics card with a Vulkan driver was found: the game would not start, or draw on the processor"
    if grep -qs 0x10de /sys/class/drm/card*/device/vendor; then
        warn "NVIDIA card: install its driver the way of your distribution, then restart (Arch: nvidia-open; Ubuntu: sudo ubuntu-drivers install; Fedora: akmod-nvidia from RPM Fusion)"
    fi
}

macos_tools() {
    xcrun --show-sdk-path >/dev/null 2>&1 && return 0
    echo "    Apple's Command Line Tools: click Install in the window that opens"
    xcode-select --install 2>/dev/null \
        || die "Apple's tools are installed but do not answer. Try: sudo xcodebuild -license accept, or sudo xcode-select --reset"
    until xcrun --show-sdk-path >/dev/null 2>&1; do sleep 5; done
}

windows_tools() {
    case "${PROCESSOR_ARCHITEW6432:-${PROCESSOR_ARCHITECTURE:-}}" in
        ARM64) die "Windows on ARM: the pinned toolchain has no Cranelift for it" ;;
    esac
    visual_cpp && return 0
    has winget || die "winget is missing: install App Installer from the Microsoft Store"
    echo "    Microsoft's C++ Build Tools, several GB: accept the administrator window"
    # Its exit code is not zero when it asks for a restart: what it installed tells
    winget install --id Microsoft.VisualStudio.2022.BuildTools --exact --source winget \
        --accept-package-agreements --accept-source-agreements --override \
        "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended" \
        || true
    visual_cpp || die "the C++ tools are not there. Open Visual Studio Installer, add \"Desktop development with C++\", then run this again"
}

# Whether the linker of Visual C++ and the Windows SDK are installed
visual_cpp() {
    studio="/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe"
    [ -x "$studio" ] || return 1
    [ -n "$("$studio" -latest -products '*' -property installationPath \
        -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64)" ] || return 1
    ls "/c/Program Files (x86)/Windows Kits/10/Lib/"*/um/x64/kernel32.lib >/dev/null 2>&1
}

system=$(uname -s)
say "System tools"
case "$system" in
    Linux) linux_packages ;;
    Darwin) macos_tools ;;
    MINGW* | MSYS* | CYGWIN*) windows_tools ;;
    *) die "$system is not supported" ;;
esac

say "Rust"
PATH="${CARGO_HOME:-$HOME/.cargo}/bin:$PATH"
if ! has rustup; then
    # A Rust of the distribution or of Homebrew may stay: the Justfile puts rustup's first
    export RUSTUP_INIT_SKIP_PATH_CHECK=yes
    folder=$(mktemp -d)
    case "$system" in
        Linux | Darwin)
            curl --proto '=https' --tlsv1.2 -sSfo "$folder/rustup.sh" https://sh.rustup.rs
            sh "$folder/rustup.sh" -y --profile minimal --default-toolchain none ;;
        *)
            curl --proto '=https' --tlsv1.2 -sSfo "$folder/rustup-init.exe" https://win.rustup.rs/x86_64
            "$folder/rustup-init.exe" -y --profile minimal --default-toolchain none ;;
    esac
    rm -rf "$folder"
fi
# The version, the components and the targets of rust-toolchain.toml
rustup toolchain install || die "rustup could not install the toolchain; if it is an old one: rustup self update"

if ! has just; then
    say "just"
    case "$system" in
        Linux | Darwin)
            curl --proto '=https' --tlsv1.2 -sSf https://just.systems/install.sh \
                | bash -s -- --to "${CARGO_HOME:-$HOME/.cargo}/bin" ;;
        *)
            winget install --id Casey.Just --exact --source winget \
                --accept-package-agreements --accept-source-agreements ;;
    esac
    again="open a new terminal, then "
fi

say "Check"
# A small program of the repository, with the compiler, the backend and the linker of the game
cargo run --quiet --package xtask -- layers >/dev/null || die "the toolchain does not build"
if [ "$system" = Linux ]; then
    pkg-config --exists alsa libudev wayland-client xkbcommon fontconfig || die "a library is missing: $(pkg-config --print-errors --exists alsa libudev wayland-client xkbcommon fontconfig 2>&1)"
    check_gpu
fi
# The column before the percentage: the name of a disk may hold spaces
free=$(df -Pk . | awk 'NR == 2 { for (i = 2; i <= NF; i++) if ($i ~ /%$/) print int($(i - 1) / 1048576) }')
[ "$free" -ge 15 ] || warn "$free GB free on this disk: the toolchain and the first build take about 13"

say "Ready: ${again:-}just play (the first build is long: 15 minutes to an hour)"
