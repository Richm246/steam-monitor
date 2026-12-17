#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Sign the exact packages from a verified build. Never upload the private key.
set -Eeuo pipefail
umask 077
if [[ $# != 4 ]]; then
    echo "Usage: bash packaging/sign-release.sh VERSION PACKAGE_DIR PRIVATE_KEY PUBLIC_KEY" >&2
    exit 2
fi
version=$1
[[ $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || exit 2
dir=$(realpath "$2")
private=$(realpath "$3")
public=$(realpath "$4")
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
openssl pkey -in "$private" -pubout -out "$work/derived.pem"
openssl pkey -pubin -in "$public" -pubout -out "$work/expected.pem"
cmp "$work/derived.pem" "$work/expected.pem"
cd "$dir"
files=("steam-monitor_${version}-1_amd64.deb" "steam-monitor-${version}-1.x86_64.rpm" "steam-monitor-${version}-linux-x86_64.tar.gz")
for file in "${files[@]}"; do
    [[ -f $file && ! -L $file ]] || { echo "Missing package: $file" >&2; exit 1; }
done
[[ -f SHA256SUMS && ! -L SHA256SUMS ]] || exit 1
# The expected manifest must cover exactly these filenames and their bytes.
sha256sum "${files[@]}" > "$work/expected-sums"
LC_ALL=C sort "$work/expected-sums" > "$work/expected-sorted"
LC_ALL=C sort SHA256SUMS > "$work/actual-sorted"
cmp "$work/expected-sorted" "$work/actual-sorted"
sha256sum --strict -c SHA256SUMS
openssl pkeyutl -sign -rawin -inkey "$private" -in SHA256SUMS -out "$work/signature"
[[ $(wc -c < "$work/signature") == 64 ]]
openssl pkeyutl -verify -rawin -pubin -inkey "$public" -in SHA256SUMS -sigfile "$work/signature"
install -m 644 "$work/signature" SHA256SUMS.sig
echo "Signed release v$version. Publish SHA256SUMS.sig alongside the original manifest and packages."
