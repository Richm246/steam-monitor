#!/usr/bin/env bash
set -Eeuo pipefail

cd "$(dirname "$0")/.."

APP_ID=io.github.rich.SteamDownloads
PACKAGE=steam-monitor
BINARY=steam-downloads-applet

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
ARCH=$(dpkg --print-architecture)
EMAIL="Richm246@users.noreply.github.com"

OUTPUT="$(realpath -m ../packages)"
mkdir -p "$OUTPUT"

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

ROOT="$WORK/package"

echo "Building Steam Monitor $VERSION..."

cargo build --release --locked

install -Dm755 "target/release/$BINARY" \
"$ROOT/usr/bin/$BINARY"

install -Dm755 target/release/steam-monitor-install \
"$ROOT/usr/libexec/steam-monitor-install"

install -Dm644 resources/app.desktop \
"$ROOT/usr/share/applications/$APP_ID.desktop"

# Remove unused file argument.
sed -i 's/^Exec=.*/Exec=steam-downloads-applet/' \
"$ROOT/usr/share/applications/$APP_ID.desktop"

install -Dm644 resources/icon.svg \
"$ROOT/usr/share/icons/hicolor/scalable/apps/$APP_ID.svg"

install -Dm644 resources/icon-red.svg \
"$ROOT/usr/share/icons/hicolor/scalable/apps/$APP_ID-red.svg"

install -Dm644 resources/app.metainfo.xml \
"$ROOT/usr/share/metainfo/$APP_ID.metainfo.xml"

install -Dm644 LICENSE \
"$ROOT/usr/share/doc/$PACKAGE/copyright"

install -Dm644 README.md \
"$ROOT/usr/share/doc/$PACKAGE/README.md"

install -Dm644 CHANGELOG.md \
"$ROOT/usr/share/doc/$PACKAGE/CHANGELOG.md"

# Calculate required shared library dependencies.
mkdir -p "$WORK/debian"

cat > "$WORK/debian/control" <<EOF
Source: steam-monitor
Section: utils
Priority: optional
Maintainer: Richm246 <$EMAIL>

Package: steam-monitor
Architecture: any
Description: Steam download monitor for COSMIC
EOF

DEPS=$(cd "$WORK" && \
    dpkg-shlibdeps -O -e"$ROOT/usr/bin/$BINARY" -e"$ROOT/usr/libexec/steam-monitor-install" \
    | sed -n 's/^shlibs:Depends=//p')

test -n "$DEPS"

mkdir -p "$ROOT/DEBIAN"

cat > "$ROOT/DEBIAN/control" <<EOF
Package: $PACKAGE
Version: $VERSION-1
Architecture: $ARCH
Maintainer: Richm246 <$EMAIL>
Section: utils
Priority: optional
Depends: $DEPS, cosmic-panel, libnotify-bin, curl, ca-certificates, openssl
Recommends: pkexec
Homepage: https://github.com/Richm246/steam-monitor
Description: Real-time Steam download monitor for COSMIC
 Monitor and control Steam downloads directly from the
 COSMIC desktop panel, with artwork, progress indicators,
 notifications and customisable appearance.
EOF

DEST="$OUTPUT/${PACKAGE}_${VERSION}-1_${ARCH}.deb"

dpkg-deb --root-owner-group --build "$ROOT" "$DEST"

echo
echo "=== PACKAGE INFORMATION ==="
dpkg-deb --info "$DEST"

echo
echo "=== PACKAGE CONTENTS ==="
dpkg-deb --contents "$DEST"

echo
echo "=== CHECKSUM ==="
(cd "$OUTPUT" && sha256sum "$(basename "$DEST")") > "$DEST.sha256"
cat "$DEST.sha256"

echo
echo "SUCCESS: Debian package created"
echo "$DEST"
