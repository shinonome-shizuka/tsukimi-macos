#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
brew_prefix=$(brew --prefix)
TSUKIMI_MACOS_SHAREDIR="$brew_prefix/share" cargo build --locked -p tsukimi
bundle=target/Tsukimi.app/Contents
resources="$bundle/Resources"
src=crates/tsukimi/resources
mkdir -p "$bundle/MacOS" "$resources"
glib-compile-resources --sourcedir="$src" --target="$resources/tsukimi.gresource" "$src/resources.gresource.xml"
glib-compile-schemas --strict --targetdir="$resources" "$src"
for po in crates/tsukimi/po/*.po; do
    language=$(basename "$po" .po)
    mkdir -p "$resources/locale/$language/LC_MESSAGES"
    msgfmt "$po" -o "$resources/locale/$language/LC_MESSAGES/tsukimi.mo"
done
cp target/debug/tsukimi "$bundle/MacOS/tsukimi"
sh scripts/build-macos-gtk.sh "$bundle"
rm -f "$bundle/MacOS/launch"
temp_dir=$(mktemp -d)
trap 'rm -rf "$temp_dir"' EXIT
iconset="$temp_dir/Tsukimi.iconset"
mkdir "$iconset"
for points in 16 32 128 256 512; do
    for scale in 1 2; do
        pixels=$((points * scale))
        suffix=""
        if [ "$scale" = 2 ]; then suffix="@2x"; fi
        rsvg-convert -w "$pixels" -h "$pixels" "$src/icons/moe.tsuna.tsukimi.svg" \
            -o "$iconset/icon_${points}x${points}${suffix}.png"
    done
done
iconutil --convert icns "$iconset" -o "$resources/Tsukimi.icns"
cat > "$bundle/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>tsukimi</string>
<key>CFBundleIconFile</key><string>Tsukimi.icns</string>
<key>CFBundleIdentifier</key><string>moe.tsuna.tsukimi</string>
<key>CFBundleShortVersionString</key><string>26.11.1</string>
<key>CFBundleVersion</key><string>26.11.103</string>
<key>CFBundleName</key><string>Tsukimi</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
codesign --force --sign - target/Tsukimi.app
