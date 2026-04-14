#!/usr/bin/env sh
set -eu

INSTALL_ROOT="${LUMINITOR_INSTALL_ROOT:-/opt/luminitor}"
CURRENT_LINK="$INSTALL_ROOT/current"
RELEASES_DIR="$INSTALL_ROOT/releases"

if [ ! -d "$RELEASES_DIR" ]; then
    echo "missing releases dir: $RELEASES_DIR" >&2
    exit 1
fi

CURRENT_TARGET="$(readlink "$CURRENT_LINK" || true)"
PREVIOUS_TARGET="$(find "$RELEASES_DIR" -mindepth 1 -maxdepth 1 -type d | sort | grep -vx "${CURRENT_TARGET:-}" | tail -n 1 || true)"

if [ -z "$PREVIOUS_TARGET" ]; then
    echo "no previous release found" >&2
    exit 1
fi

ln -sfn "$PREVIOUS_TARGET" "$CURRENT_LINK"
systemctl restart luminitor.service
echo "rolled back to $PREVIOUS_TARGET"
