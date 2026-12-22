#!/usr/bin/env bash
# Packs a built launcher for macOS (Apple silicon), as archives.yml does for each nightly:
#
#     apps/launcher/packaging/macos/package.sh BINARY VERSION OUTPUT_DIR
#
# BINARY is `target/release/rustcraft-launcher` built on a Mac, VERSION the launcher's version
# (`0.N`, RUSTCRAFT_LAUNCHER_VERSION), OUTPUT_DIR the folder that receives:
#
# - `rustcraft-launcher-macos-aarch64.app.tar.gz`: the bundle `rustcraft launcher.app` at its root,
#   the file the launchers installed update from (signed by `cargo xtask ship sign`, key `macos-aarch64`);
# - `rustcraft-launcher-macos-aarch64.dmg`: the same bundle and a link to /Applications, for a
#   first install only (never in the index, not signed).
#
# The bundle is signed ad hoc (no Apple developer account) and not notarized: Gatekeeper refuses it
# the first time, until "Open Anyway" in System Settings, Privacy & Security. Runs on macOS only:
# sips, iconutil, codesign and hdiutil come with the system.
set -euo pipefail

if [ $# -ne 3 ]; then
	sed -n '2,16p' "$0" | sed 's/^# \{0,1\}//'
	exit 2
fi
if [ "$(uname -s)" != Darwin ]; then
	echo "package.sh: runs on macOS only (sips, iconutil, codesign, hdiutil)" >&2
	exit 1
fi

binary=$1
version=$2
output=$3
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../.." && pwd)
# The game's icon, which the launcher's (apps/launcher/assets/icon.png) is at 256 px; the largest here
icon_png=$root/assets/icons/hicolor/512x512/apps/rustcraft.png

name="rustcraft launcher"
stem=rustcraft-launcher-macos-aarch64

[ -f "$binary" ] || { echo "package.sh: no binary at $binary" >&2; exit 1; }
# CFBundleVersion takes numbers and dots only: a local build's `0.N-local.<commit>` keeps `0.N`
bundle_version=${version%%[!0-9.]*}
case $bundle_version in
'' | .* | *. | *..*)
	echo "package.sh: the version '$version' does not start with numbers (0.N)" >&2
	exit 1
	;;
esac

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
mkdir -p "$output"
output=$(cd "$output" && pwd)

# The bundle, in a folder of its own: the .dmg is made from that folder
stage=$work/stage
app=$stage/$name.app
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"
install -m 755 "$binary" "$app/Contents/MacOS/rustcraft-launcher"
# The license of the CJK font the binary embeds
install -m 644 "$root/apps/launcher/assets/fonts/rustcraft-cjk-OFL.txt" "$app/Contents/Resources/"
sed -e "s/@VERSION@/$version/g" -e "s/@BUNDLE_VERSION@/$bundle_version/g" \
	"$here/Info.plist" > "$app/Contents/Info.plist"
printf 'APPL????' > "$app/Contents/PkgInfo"
plutil -lint "$app/Contents/Info.plist" > /dev/null

# The icon: an .iconset of every size iconutil knows, from the 512 px PNG (the largest drawn)
iconset=$work/rustcraft-launcher.iconset
mkdir -p "$iconset"
for size in 16 32 128 256 512; do
	sips -z "$size" "$size" "$icon_png" --out "$iconset/icon_${size}x${size}.png" > /dev/null
	# 512@2x (1024) scaled up from the 512: iconutil may refuse an iconset without it
	double=$((size * 2))
	sips -z "$double" "$double" "$icon_png" --out "$iconset/icon_${size}x${size}@2x.png" > /dev/null
done
iconutil --convert icns --output "$app/Contents/Resources/rustcraft-launcher.icns" "$iconset"

# Ad hoc: a signature with no identity, which Apple silicon requires of every binary it runs; the
# whole bundle is sealed (Info.plist, icon), so an edit after this breaks it
codesign --force --deep --sign - "$app"
codesign --verify --deep --strict "$app"

# The update: the bundle at the root, its modes kept. COPYFILE_DISABLE: no `._` files of
# extended attributes beside each file (bsdtar on macOS)
COPYFILE_DISABLE=1 tar -czf "$output/$stem.app.tar.gz" -C "$stage" "$name.app"

# The first install: drag the bundle onto the link to /Applications
ln -s /Applications "$stage/Applications"
rm -f "$output/$stem.dmg"
hdiutil create -quiet -volname "$name" -srcfolder "$stage" -format UDZO -fs HFS+ \
	"$output/$stem.dmg"

echo "$output/$stem.app.tar.gz"
echo "$output/$stem.dmg"
