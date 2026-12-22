#!/usr/bin/env bash
# Packs a built launcher into an AppImage, as archives.yml does for each nightly:
#
#     apps/launcher/packaging/appimage.sh BINARY OUTPUT [TOOLS]
#
# BINARY is `target/release/rustcraft-launcher`, OUTPUT the AppImage to write. TOOLS is a folder
# for appimagetool and the AppImage runtime (a temporary one by default): each is downloaded once
# at the version pinned below and refused unless its SHA-256 is the one written here. To move to
# a newer one, change its URL and SHA-256 together (the `digest` of the asset on GitHub).
#
# The AppImage holds the binary, and the license of the CJK font it embeds: like the bare binary,
# it loads libGL, X11 and Wayland from the system. AppRun is a link to the binary; the runtime
# gives it APPIMAGE (the AppImage's path, which the launcher replaces when it updates itself) and
# APPDIR (its mount).
set -euo pipefail

APPIMAGETOOL_URL=https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-x86_64.AppImage
APPIMAGETOOL_SHA256=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0
# The runtime at the head of the AppImage: appimagetool would fetch the newest one otherwise
RUNTIME_URL=https://github.com/AppImage/type2-runtime/releases/download/20251108/runtime-x86_64
RUNTIME_SHA256=2fca8b443c92510f1483a883f60061ad09b46b978b2631c807cd873a47ec260d

if [ $# -lt 2 ] || [ $# -gt 3 ]; then
	sed -n '2,13p' "$0" | sed 's/^# \{0,1\}//'
	exit 2
fi
binary=$(realpath "$1")
output=$(realpath -m "$2")
here=$(dirname "$(realpath "$0")")
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
tools=${3:-$work/tools}
mkdir -p "$tools"

# Downloaded to a file of its own, checked, then made executable: never run unchecked
fetch() {
	local url=$1 sha256=$2 file=$tools/$(basename "$1")
	if ! echo "$sha256  $file" | sha256sum --check --status 2>/dev/null; then
		curl --fail --location --silent --show-error --retry 3 --output "$file.part" "$url"
		echo "$sha256  $file.part" | sha256sum --check --quiet
		mv "$file.part" "$file"
	fi
	chmod +x "$file"
}
fetch "$APPIMAGETOOL_URL" "$APPIMAGETOOL_SHA256"
fetch "$RUNTIME_URL" "$RUNTIME_SHA256"

app=$work/AppDir
mkdir -p "$app/usr/bin" "$app/usr/share/applications" "$app/usr/share/icons/hicolor/256x256/apps"
install -m 755 "$binary" "$app/usr/bin/rustcraft-launcher"
ln -s usr/bin/rustcraft-launcher "$app/AppRun"
install -Dm 644 "$here/../assets/fonts/rustcraft-cjk-OFL.txt" \
	"$app/usr/share/licenses/rustcraft-launcher/rustcraft-cjk-OFL.txt"
install -m 644 "$here/rustcraft-launcher.desktop" "$app/usr/share/applications/"
ln -s usr/share/applications/rustcraft-launcher.desktop "$app/rustcraft-launcher.desktop"
install -m 644 "$here/../assets/icon.png" "$app/usr/share/icons/hicolor/256x256/apps/rustcraft-launcher.png"
ln -s usr/share/icons/hicolor/256x256/apps/rustcraft-launcher.png "$app/rustcraft-launcher.png"
ln -s rustcraft-launcher.png "$app/.DirIcon"

# Extracted and run rather than mounted: FUSE is missing on most CI runners
ARCH=x86_64 APPIMAGE_EXTRACT_AND_RUN=1 "$tools/$(basename "$APPIMAGETOOL_URL")" \
	--no-appstream --runtime-file "$tools/$(basename "$RUNTIME_URL")" "$app" "$output"
chmod +x "$output"
