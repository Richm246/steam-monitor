#!/usr/bin/env bash
set -Eeuo pipefail

BASE="$(cd "$(dirname "$0")" && pwd)"
DRY_RUN=false

if [[ "${1:-}" == "--dry-run" ]]; then
    DRY_RUN=true
    shift
fi

PACKAGES="${1:-$BASE/../packages}"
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

verify() {
    local file="$1"
    local expected actual

    test -f "$file"
    test -f "$file.sha256"

    expected=$(awk 'NR==1 {print $1}' "$file.sha256")
    actual=$(sha256sum "$file" | cut -d' ' -f1)

    if [[ "$expected" != "$actual" ]]; then
        echo "Checksum verification failed!"
        exit 1
    fi

    echo "Checksum verified: $(basename "$file")"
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
        run sudo apt install "$(realpath "$FILE")"
        ;;

    *fedora*)
        FILE="$PACKAGES/steam-monitor-${MONITOR_VERSION}-1.x86_64.rpm"
        verify "$FILE"
        echo "Installation method: DNF"
        echo "Warning: Fedora support is experimental."
        run sudo dnf install "$(realpath "$FILE")"
        ;;

    *arch*|*cachyos*|*endeavouros*|*manjaro*)
        FILE="$PACKAGES/steam-monitor-${MONITOR_VERSION}-linux-x86_64.tar.gz"
        verify "$FILE"
        test -f "$PACKAGES/arch/PKGBUILD"

        echo "Installation method: makepkg / Pacman"
        echo "Warning: Arch support is experimental."

        if $DRY_RUN; then
            echo "Would build and install the Arch package."
        else
            command -v makepkg >/dev/null
            WORK=$(mktemp -d)
            trap 'rm -rf "$WORK"' EXIT
            cp "$PACKAGES/arch/PKGBUILD" "$WORK/"
            cp "$FILE" "$WORK/"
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
