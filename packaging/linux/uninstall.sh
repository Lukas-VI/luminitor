#!/usr/bin/env sh
set -eu

INSTALL_ROOT="${LUMINITOR_INSTALL_ROOT:-/opt/luminitor}"
REMOVE_CONFIG="${LUMINITOR_REMOVE_CONFIG:-0}"

systemctl disable --now luminitor.service || true
rm -f /etc/systemd/system/luminitor.service
systemctl daemon-reload

rm -rf "$INSTALL_ROOT/current" "$INSTALL_ROOT/releases"

if [ "$REMOVE_CONFIG" = "1" ]; then
    rm -rf "$INSTALL_ROOT/shared"
fi
