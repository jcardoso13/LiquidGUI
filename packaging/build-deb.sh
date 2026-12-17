#!/bin/sh
# Build the LiquidGUI Debian package.
#
#   ./packaging/build-deb.sh          # -> dist/liquid-gui_<version>_$(dpkg --print-architecture).deb
#
# Requires: cargo, dpkg-deb (standard on Debian/Ubuntu).

set -eu

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
PKG=liquid-gui
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)"
REVISION=1
ARCH="$(dpkg --print-architecture)"
MAINTAINER="João Cardoso <jpcardoso@outlook.pt>"
STAGE="$ROOT/packaging/build/${PKG}_${VERSION}-${REVISION}_${ARCH}"
DEST="$ROOT/packaging/build/${PKG}_${VERSION}-${REVISION}_${ARCH}.deb"

echo "==> building ${PKG} ${VERSION} (release)"
cargo build --release --manifest-path "$ROOT/Cargo.toml"

echo "==> staging package tree at $STAGE"
rm -rf "$STAGE"
mkdir -p "$STAGE/DEBIAN" \
         "$STAGE/usr/bin" \
         "$STAGE/usr/lib/$PKG" \
         "$STAGE/usr/share/applications" \
         "$STAGE/usr/share/icons/hicolor/256x256/apps" \
         "$STAGE/usr/share/icons/hicolor/scalable/apps" \
         "$STAGE/usr/share/doc/$PKG"

install -m 0755 "$ROOT/target/release/$PKG"        "$STAGE/usr/lib/$PKG/$PKG"
install -m 0755 "$ROOT/packaging/liquid-gui.sh"     "$STAGE/usr/bin/liquid-gui"
install -m 0644 "$ROOT/packaging/liquid-gui.desktop" "$STAGE/usr/share/applications/liquid-gui.desktop"
install -m 0644 "$ROOT/packaging/liquid-gui.png"     "$STAGE/usr/share/icons/hicolor/256x256/apps/liquid-gui.png"
install -m 0644 "$ROOT/packaging/liquid-gui.svg"     "$STAGE/usr/share/icons/hicolor/scalable/apps/liquid-gui.svg"
install -m 0644 "$ROOT/README.md"                   "$STAGE/usr/share/doc/$PKG/README.md"

# Debian policy documents
cat > "$STAGE/usr/share/doc/$PKG/copyright" <<EOF
Format: https://www.debian.org/doc/packaging-manuals/copyright-format/1.0/
Upstream-Name: liquid-gui
Source: local

Files: *
Copyright: 2026 $MAINTAINER
License: MIT
 Permission is hereby granted, free of charge, to any person obtaining a
 copy of this software and associated documentation files (the "Software"),
 to deal in the Software without restriction, including without limitation
 the rights to use, copy, modify, merge, publish, distribute, sublicense,
 and/or sell copies of the Software, and to permit persons to whom the
 Software is furnished to do so, subject to the following conditions:
 .
 The above copyright notice and this permission notice shall be included
 in all copies or substantial portions of the Software.
 .
 THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS
 OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
 MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
 IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
 CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
 TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
 SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
EOF

{
    echo "${PKG} (${VERSION}-${REVISION}) unstable; urgency=low"
    echo
    echo "  * Initial release: JSON input editor, Liquid template editor and"
    echo "    live rendered output powered by Fluid-rs."
    echo
    echo " -- $MAINTAINER  $(date -R)"
} | gzip -9n > "$STAGE/usr/share/doc/$PKG/changelog.Debian.gz"

INSTALLED_SIZE="$(du -sk "$STAGE/usr" | cut -f1)"

cat > "$STAGE/DEBIAN/control" <<EOF
Package: $PKG
Version: ${VERSION}-${REVISION}
Section: utils
Priority: optional
Architecture: $ARCH
Installed-Size: $INSTALLED_SIZE
Maintainer: $MAINTAINER
Depends: libc6 (>= 2.34), libgcc-s1, libfreetype6, libxcb1, libxkbcommon0, libxkbcommon-x11-0
Recommends: libvulkan1, libwayland-client0, libfontconfig1
Homepage: https://github.com/jcardoso13/opencodelab
Description: GPU-accelerated desktop workbench for the Liquid template language
 LiquidGUI is a GPUI-powered desktop studio for the Liquid template language
 backed by Fluid-rs, a Rust port of the Fluid .NET implementation. It provides
 a syntax-highlighted JSON data-model editor, a Liquid + HTML template editor
 with code folding, and a live rendered output pane across three resizable
 layouts, with NTT DATA-inspired dark and light themes and an interactive
 Liquid language reference.
EOF

mkdir -p "$ROOT/dist"
dpkg-deb --build --root-owner-group "$STAGE" "$DEST" >/dev/null
cp "$DEST" "$ROOT/dist/"

echo "==> package ready:"
dpkg-deb --info "$ROOT/dist/$(basename "$DEST")" | sed 's/^/    /'
echo
echo "    install with:  sudo dpkg -i \"$ROOT/dist/$(basename "$DEST")\""
