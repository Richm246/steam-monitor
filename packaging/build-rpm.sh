#!/usr/bin/env bash
set -Eeuo pipefail

cd "$(dirname "$0")/.."

VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
ARCH=$(uname -m)

OUTPUT="$(realpath -m ../packages)"
ARCHIVE="steam-monitor-${VERSION}-linux-${ARCH}.tar.gz"

test -f "$OUTPUT/$ARCHIVE"

(
    cd "$OUTPUT"
    sha256sum -c "$ARCHIVE.sha256"
)

WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT

mkdir -p "$WORK"/{BUILD,BUILDROOT,RPMS,SOURCES,SPECS,SRPMS}

cp "$OUTPUT/$ARCHIVE" "$WORK/SOURCES/"

rpmbuild -bb \
    --define "_topdir $WORK" \
    --define "monitor_version $VERSION" \
    --define "monitor_arch $ARCH" \
    packaging/steam-monitor.spec

PACKAGE=$(find "$WORK/RPMS" -name '*.rpm' -type f -print -quit)
test -n "$PACKAGE"

cp "$PACKAGE" "$OUTPUT/"
cd "$OUTPUT"

NAME=$(basename "$PACKAGE")

sha256sum "$NAME" > "$NAME.sha256"

echo
echo "=== RPM INFORMATION ==="
rpm -qip "$NAME"

echo
echo "=== RPM CONTENTS ==="
rpm -qlp "$NAME"

echo
echo "=== RPM DEPENDENCIES ==="
rpm -qpR "$NAME"

echo
echo "=== CHECKSUM ==="
sha256sum -c "$NAME.sha256"

echo
echo "SUCCESS: RPM package created"
echo "$OUTPUT/$NAME"
