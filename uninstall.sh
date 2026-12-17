#!/usr/bin/env bash
set -Eeuo pipefail

DRY_RUN=false

case "${1:-}" in
    --dry-run) DRY_RUN=true ;;
    "") ;;
    *) echo "Usage: $0 [--dry-run]"; exit 1 ;;
esac

source /etc/os-release

echo "================================"
echo " Steam Monitor Uninstaller"
echo "================================"
echo "Distribution: $PRETTY_NAME"
echo "Personal settings will be preserved."
echo

run() {
    if $DRY_RUN; then
        printf 'Would run: '
        printf '%q ' "$@"
        printf '\n'
    else
        "$@"
    fi
}

if ! $DRY_RUN; then
    echo "Remove Steam Monitor from your COSMIC panel first."
    read -rp "Continue with uninstallation? [y/N] " CONFIRM

    if [[ "${CONFIRM,,}" != "y" ]]; then
        echo "Cancelled."
        exit 0
    fi
fi

case "$ID ${ID_LIKE:-}" in
    *debian*|*ubuntu*|pop*)
        if [[ "$(dpkg-query -W -f='${Status}' steam-monitor 2>/dev/null || true)" != "install ok installed" ]]; then
            echo "Steam Monitor is not installed through APT."
            exit 1
        fi

        run sudo apt remove steam-monitor
        ;;

    *fedora*)
        rpm -q steam-monitor
        run sudo dnf --setopt=clean_requirements_on_remove=False remove steam-monitor
        ;;

    *arch*|*cachyos*|*endeavouros*|*manjaro*)
        pacman -Q steam-monitor-bin
        run sudo pacman -R steam-monitor-bin
        ;;

    *)
        echo "Unsupported installation method."
        exit 1
        ;;
esac

echo

if $DRY_RUN; then
    echo "SUCCESS: Dry run completed. Nothing removed."
else
    echo "SUCCESS: Steam Monitor uninstalled."
    echo "Personal settings preserved."
fi
