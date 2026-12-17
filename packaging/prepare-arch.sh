#!/usr/bin/env bash
set -Eeuo pipefail

cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)

OUTPUT="$(realpath -m ../packages)"
ARCHIVE="steam-monitor-${VERSION}-linux-x86_64.tar.gz"
DEST="$OUTPUT/arch"

(
    cd "$OUTPUT"
    sha256sum -c "$ARCHIVE.sha256"
)

CHECKSUM=$(sha256sum "$OUTPUT/$ARCHIVE" | cut -d' ' -f1)

mkdir -p "$DEST"

sed \
    -e "s/@VERSION@/$VERSION/g" \
    -e "s/@CHECKSUM@/$CHECKSUM/g" \
    packaging/arch/PKGBUILD.in > "$DEST/PKGBUILD"

cp "$OUTPUT/$ARCHIVE" "$DEST/"

bash -n "$DEST/PKGBUILD"

echo
echo "=== ARCH PACKAGE RECIPE ==="
cat "$DEST/PKGBUILD"

echo
echo "SUCCESS: Arch package recipe prepared"
echo "$DEST"
echo "Native makepkg testing still required."
