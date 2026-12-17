#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Exercise verification with a disposable key in a separate source fixture.
# Never use the maintainer signing key in CI.
set -Eeuo pipefail
umask 077
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
name="steam-monitor_${version}-1_amd64.deb"
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
mkdir -p "$work/source/resources" "$work/packages"
cp install.sh Cargo.toml "$work/source/"
cp "../packages/$name" ../packages/SHA256SUMS "$work/packages/"
openssl genpkey -algorithm ED25519 -out "$work/test-key.pem"
openssl pkey -in "$work/test-key.pem" -pubout -out "$work/source/resources/release-signing-public.pem"
openssl pkeyutl -sign -rawin -inkey "$work/test-key.pem" \
    -in "$work/packages/SHA256SUMS" -out "$work/packages/SHA256SUMS.sig"
dry_run() { bash "$work/source/install.sh" --dry-run "$work/packages"; }
dry_run
# A missing signature must fail before any package manager is invoked.
mv "$work/packages/SHA256SUMS.sig" "$work/signature"
if dry_run; then echo "Unsigned manifest accepted" >&2; exit 1; fi
cp "$work/signature" "$work/packages/SHA256SUMS.sig"
printf x >> "$work/packages/SHA256SUMS"
if dry_run; then echo "Modified manifest accepted" >&2; exit 1; fi
cp ../packages/SHA256SUMS "$work/packages/"
printf x >> "$work/packages/$name"
if dry_run; then echo "Modified package accepted" >&2; exit 1; fi
echo "Signed installer dry-run and rejection tests passed."
