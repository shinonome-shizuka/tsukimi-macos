#!/bin/sh
# Build only the GTK dylib used in the application bundle. Keep its data and
# module paths pointed at the matching Homebrew installation.
set -eu
gtk_prefix=$(brew --prefix gtk4)
version=$(PKG_CONFIG_PATH="$gtk_prefix/lib/pkgconfig" pkg-config --modversion gtk4)
root="target/macos-gtk/$version"
src="$root/src"
build="$root/build"
patch_dir="$(pwd)/scripts"
if [ ! -d "$src" ]; then
    mkdir -p "$root"
    git clone --depth=1 --branch "$version" https://github.com/GNOME/gtk.git "$src"
fi
for patch_file in "$patch_dir"/gtk4-macos-*.patch; do
    if ! git -C "$src" apply --reverse --check "$patch_file" 2>/dev/null; then
        git -C "$src" apply "$patch_file"
    fi
done
meson setup "$build" "$src" --prefix="$gtk_prefix" --buildtype=release \
    --wrap-mode=nodownload -Dbuild-demos=false -Dbuild-examples=false \
    -Dbuild-tests=false -Dbuild-testsuite=false -Dintrospection=disabled \
    -Dman-pages=false -Dmedia-gstreamer=disabled -Dvulkan=disabled \
    -Dx11-backend=false -Dmacos-backend=true
ninja -C "$build" gtk/libgtk-4.1.dylib
frameworks="$1/Frameworks"
mkdir -p "$frameworks" "$1/Resources/licenses/gtk4"
cp "$build/gtk/libgtk-4.1.dylib" "$frameworks/"
cp "$src/COPYING" "$patch_dir"/gtk4-macos-*.patch "$1/Resources/licenses/gtk4/"
printf '%s\n' "https://github.com/GNOME/gtk/commit/$(git -C "$src" rev-parse HEAD)" > "$1/Resources/licenses/gtk4/source.txt"
# Match the install name that libadwaita uses so dyld shares one GTK instance.
install_name_tool -id "$gtk_prefix/lib/libgtk-4.1.dylib" "$frameworks/libgtk-4.1.dylib"
install_name_tool -change "$gtk_prefix/lib/libgtk-4.1.dylib" \
    '@executable_path/../Frameworks/libgtk-4.1.dylib' "$1/MacOS/tsukimi"
codesign --force --sign - "$frameworks/libgtk-4.1.dylib"
