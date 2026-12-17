#!/usr/bin/env bash
set -Eeuo pipefail

cd "$(dirname "$0")/.."

APP_ID=io.github.rich.SteamDownloads
BINARY=steam-downloads-applet

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
ARCH=$(uname -m)
NAME="steam-monitor-${VERSION}-linux-${ARCH}"

OUTPUT="$(realpath -m ../packages)"
mkdir -p "$OUTPUT"

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

ROOT="$WORK/$NAME"

echo "Building Steam Monitor $VERSION..."

cargo build --release --locked

install -Dm755 "target/release/$BINARY" \
"$ROOT/bin/$BINARY"

install -Dm644 resources/app.desktop \
"$ROOT/share/applications/$APP_ID.desktop"

sed -i 's/^Exec=.*/Exec=steam-downloads-applet/' \
"$ROOT/share/applications/$APP_ID.desktop"

install -Dm644 resources/icon.svg \
"$ROOT/share/icons/hicolor/scalable/apps/$APP_ID.svg"

install -Dm644 resources/icon-red.svg \
"$ROOT/share/icons/hicolor/scalable/apps/$APP_ID-red.svg"

install -Dm644 resources/app.metainfo.xml \
"$ROOT/share/metainfo/$APP_ID.metainfo.xml"

install -Dm644 LICENSE "$ROOT/LICENSE"
install -Dm644 README.md "$ROOT/README.md"
install -Dm644 CHANGELOG.md "$ROOT/CHANGELOG.md"

cat > "$ROOT/COMPATIBILITY.txt" <<EOF
Steam Monitor $VERSION

Architecture: $ARCH
Build environment: $(getconf GNU_LIBC_VERSION)

Requires a compatible COSMIC desktop environment.
Requires Steam for download monitoring.
Requires notify-send for desktop notifications.
Requires curl and trusted CA certificates for public release checks.
Requires OpenSSL 3 for Ed25519 release verification.

This archive is not a self-contained Linux binary.
Compatible system libraries are required.
EOF

ldd "target/release/$BINARY" > "$ROOT/LIBRARIES.txt"

tar -czf "$OUTPUT/$NAME.tar.gz" \
-C "$WORK" "$NAME"

cd "$OUTPUT"

sha256sum "$NAME.tar.gz" > "$NAME.tar.gz.sha256"
sha256sum -c "$NAME.tar.gz.sha256"

echo
echo "=== ARCHIVE CONTENTS ==="
tar -tzf "$NAME.tar.gz"

echo
echo "=== PACKAGE SIZE ==="
ls -lh "$NAME.tar.gz"

echo
echo "SUCCESS: Generic Linux archive created"
