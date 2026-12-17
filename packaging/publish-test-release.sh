#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Maintainer-only release publisher. No private key leaves this machine.
set -Eeuo pipefail
umask 077
export GH_HOST=github.com
export GH_PROMPT_DISABLED=1
REPO=Richm246/steam-monitor
KEYDIR="$HOME/.config/steam-monitor-signing"
if [[ $# != 2 || ! $1 =~ ^[0-9]+$ || ! $2 =~ ^[0-9a-f]{40}$ ]]; then
    echo "Usage: steam-monitor-release RUN_ID EXPECTED_COMMIT" >&2
    exit 2
fi
run=$1
commit=$2
work=$(mktemp -d)
trap 'rm -rf -- "$work"' EXIT
cd "$work"
# Do not infer the release source from a mutable branch or the newest build.
run_info=$(gh api "repos/$REPO/actions/runs/$run" --jq '[.head_sha,.status,.conclusion,.event,.path,.head_branch,.head_repository.full_name] | @tsv')
IFS=$'\t' read -r sha status conclusion event workflow branch source <<< "$run_info"
[[ $sha == "$commit" && $status == completed && $conclusion == success &&
   $event == workflow_dispatch && $workflow == .github/workflows/build.yml &&
   $branch == feature/update-checker && $source == "$REPO" ]] ||
    { echo "Unexpected workflow source, commit or result; refusing to sign." >&2; exit 1; }

gh api -H "Accept: application/vnd.github.raw+json" \
    "repos/$REPO/contents/Cargo.toml?ref=$commit" > Cargo.toml
version=$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)
[[ $version =~ ^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)$ ]] || exit 1
tag="v$version"
# Refuse existing tags, including tags with no release attached.
existing=$(gh api "repos/$REPO/git/matching-refs/tags/$tag" --jq '.[].ref')
if grep -Fxq "refs/tags/$tag" <<< "$existing"; then
    echo "Tag already exists; refusing to replace it." >&2
    exit 1
fi
# Pin the public key independently of any downloaded release or build.
cat > trusted-key.pem <<'KEY'
-----BEGIN PUBLIC KEY-----
MCowBQYDK2VwAyEAVkC4FHpwV0Ko1rkksok9RxIqzu1fYUrBAl8k69dmWS4=
-----END PUBLIC KEY-----
KEY
cmp trusted-key.pem "$KEYDIR/release-signing-public.pem"
[[ -f "$KEYDIR/release-signing-private.pem" && ! -L "$KEYDIR/release-signing-private.pem" ]]
gh run download "$run" --repo "$REPO" --name steam-monitor-linux-packages --dir packages
cd packages
files=("steam-monitor_${version}-1_amd64.deb" "steam-monitor-${version}-1.x86_64.rpm" "steam-monitor-${version}-linux-x86_64.tar.gz")
for file in "${files[@]}" SHA256SUMS; do
    [[ -f $file && ! -L $file ]] || { echo "Missing or invalid file: $file" >&2; exit 1; }
done
sha256sum "${files[@]}" > ../expected-sums
LC_ALL=C sort ../expected-sums > ../expected-sorted
LC_ALL=C sort SHA256SUMS > ../actual-sorted
cmp ../expected-sorted ../actual-sorted
sha256sum --strict -c SHA256SUMS
[[ $(dpkg-deb -f "${files[0]}" Package) == steam-monitor &&
   $(dpkg-deb -f "${files[0]}" Version) == "$version-1" &&
   $(dpkg-deb -f "${files[0]}" Architecture) == amd64 ]] ||
    { echo "Unexpected Debian package metadata." >&2; exit 1; }

gh api -H "Accept: application/vnd.github.raw+json" \
    "repos/$REPO/contents/CHANGELOG.md?ref=$commit" > ../CHANGELOG.md
awk -v wanted="## $version" '
    $0 == wanted { active=1; next }
    active && /^## / { exit }
    active { print }
' ../CHANGELOG.md > ../notes.md
grep -q '[^[:space:]]' ../notes.md
printf '\nRepository: %s\nBuild: %s\nCommit: %s\nRelease: %s (private test / pre-release)\n\n' "$REPO" "$run" "$commit" "$tag"
cat ../notes.md
printf '\nType %s to approve signing and publishing this exact build: ' "$tag"
read -r answer </dev/tty
[[ $answer == "$tag" ]] || { echo "Cancelled."; exit 1; }
# A private key that does not match the pinned key cannot produce a
# publishable signature. Only one passphrase prompt is needed.
openssl pkeyutl -sign -rawin -inkey "$KEYDIR/release-signing-private.pem" \
    -in SHA256SUMS -out SHA256SUMS.sig
[[ $(wc -c < SHA256SUMS.sig) == 64 ]]
openssl pkeyutl -verify -rawin -pubin -inkey ../trusted-key.pem \
    -in SHA256SUMS -sigfile SHA256SUMS.sig
sha256sum --strict -c SHA256SUMS

# Create the release with all signed assets in one invocation.
# gh uploads to a draft first and publishes only after upload succeeds.
# The tag was checked above; the release command refuses existing releases.
gh release create "$tag" --repo "$REPO" --target "$commit" --prerelease \
    --title "Steam Monitor $tag" --notes-file ../notes.md \
    "${files[@]}" SHA256SUMS SHA256SUMS.sig
printf '\nPublished %s. Use the graphical updater to test it.\n' "$tag"
