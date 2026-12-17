#!/usr/bin/env bash
set -Eeuo pipefail

BASE="$(cd "$(dirname "$0")" && pwd)"
DRY_RUN=false

if [[ "${1:-}" == "--dry-run" ]]; then
    DRY_RUN=true
    shift
fi

if [[ $# -gt 1 ]]; then
    echo "Usage: $0 [--dry-run] [packages-directory]" >&2
    exit 2
fi
PACKAGES="$(realpath "${1:-$BASE/../packages}")"
MONITOR_VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$BASE/Cargo.toml" | head -n 1)
ARCH=$(uname -m)

if [[ "$ARCH" != "x86_64" ]]; then
    echo "Unsupported architecture: $ARCH"
    exit 1
fi

if [[ "$EUID" -eq 0 ]]; then
    echo "Run as a normal user, not root."
    exit 1
fi

source /etc/os-release

echo "================================"
echo " Steam Monitor Installer"
echo "================================"
echo "Version: $MONITOR_VERSION"
echo "Distribution: $PRETTY_NAME"
echo "Architecture: $ARCH"
echo

# Stage the selected package in a private directory. Do not trust a
# public key or executable recipe supplied with the downloaded packages.
umask 077
WORK=$(mktemp -d)
trap 'rm -rf -- "$WORK"' EXIT

verify() {
    local file="$1" name expected actual
    name=$(basename "$file")
    for item in "$file" "$PACKAGES/SHA256SUMS" "$PACKAGES/SHA256SUMS.sig"; do
        [[ -f "$item" && ! -L "$item" ]] || { echo "Missing or invalid file: $item" >&2; exit 1; }
    done
    cp -- "$file" "$WORK/$name"
    cp -- "$PACKAGES/SHA256SUMS" "$PACKAGES/SHA256SUMS.sig" "$WORK/"
    openssl pkeyutl -verify -rawin -pubin \
        -inkey "$BASE/resources/release-signing-public.pem" \
        -in "$WORK/SHA256SUMS" -sigfile "$WORK/SHA256SUMS.sig"
    expected=$(awk -v name="$name" '$2 == name && NF == 2 { print $1 }' "$WORK/SHA256SUMS")
    [[ $expected =~ ^[0-9a-fA-F]{64}$ ]] || { echo "Missing or ambiguous signed checksum" >&2; exit 1; }
    actual=$(sha256sum "$WORK/$name" | cut -d' ' -f1)
    [[ "${expected,,}" == "$actual" ]] || { echo "Signed checksum verification failed!" >&2; exit 1; }
    FILE="$WORK/$name"
    CHECKSUM="$actual"
    echo "Signature and checksum verified: $name"
}

run() {
    if $DRY_RUN; then
        printf 'Would run: '
        printf '%q ' "$@"
        printf '\n'
    else
        "$@"
    fi
}

case "$ID ${ID_LIKE:-}" in
    *debian*|*ubuntu*|pop*)
        FILE="$PACKAGES/steam-monitor_${MONITOR_VERSION}-1_amd64.deb"
        verify "$FILE"
        echo "Installation method: APT"
        chmod 755 "$WORK"
        chmod 644 "$FILE"
        run sudo apt install "$FILE"
        ;;

    *fedora*)
        FILE="$PACKAGES/steam-monitor-${MONITOR_VERSION}-1.x86_64.rpm"
        verify "$FILE"
        echo "Installation method: DNF"
        echo "Warning: Fedora support is experimental."
        chmod 755 "$WORK"
        chmod 644 "$FILE"
        run sudo dnf install "$FILE"
        ;;

    *arch*|*cachyos*|*endeavouros*|*manjaro*)
        FILE="$PACKAGES/steam-monitor-${MONITOR_VERSION}-linux-x86_64.tar.gz"
        verify "$FILE"
        sed -e "s/@VERSION@/$MONITOR_VERSION/g" -e "s/@CHECKSUM@/$CHECKSUM/g" \
            "$BASE/packaging/arch/PKGBUILD.in" > "$WORK/PKGBUILD"
        bash -n "$WORK/PKGBUILD"

        echo "Installation method: makepkg / Pacman"
        echo "Warning: Arch support is experimental."

        if $DRY_RUN; then
            echo "Would build and install the Arch package."
        else
            command -v makepkg >/dev/null
            cd "$WORK"
            makepkg --syncdeps --install
        fi
        ;;

    *)
        echo "No native package available for $PRETTY_NAME."
        echo "Generic installation support is planned."
        exit 1
        ;;
esac

echo

if $DRY_RUN; then
    echo "SUCCESS: Dry run completed. Nothing installed."
else
    echo "SUCCESS: Steam Monitor installed."
    echo "Add Steam Monitor through COSMIC Panel settings."
fi
