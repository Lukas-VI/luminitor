#!/usr/bin/env sh
set -eu

ROOT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd)"
RELEASE_ID="${LUMINITOR_RELEASE_ID:-$(date +%Y%m%d%H%M%S)}"
INSTALL_ROOT="${LUMINITOR_INSTALL_ROOT:-/opt/luminitor}"
RELEASE_DIR="$INSTALL_ROOT/releases/$RELEASE_ID"
CURRENT_LINK="$INSTALL_ROOT/current"
SHARED_DIR="$INSTALL_ROOT/shared"
SHARED_CONFIG="$SHARED_DIR/luminitor.toml"
SERVICE_TARGET="/etc/systemd/system/luminitor.service"
FORCE_CONFIG="${LUMINITOR_FORCE_CONFIG:-0}"

if [ -x "$ROOT_DIR/bin/luminitor-agent" ]; then
    AGENT_SOURCE="$ROOT_DIR/bin/luminitor-agent"
    PLUGIN_SOURCE="$ROOT_DIR/bin/demo-plugin"
    CONFIG_SOURCE="$ROOT_DIR/config/luminitor.toml"
    SERVICE_SOURCE="$ROOT_DIR/scripts/luminitor.service"
else
    AGENT_SOURCE="$ROOT_DIR/target/release/luminitor-agent"
    PLUGIN_SOURCE="$ROOT_DIR/target/release/demo-plugin"
    CONFIG_SOURCE="$ROOT_DIR/examples/config/ubuntu.toml"
    SERVICE_SOURCE="$ROOT_DIR/packaging/linux/luminitor.service"
fi

install -d "$RELEASE_DIR" "$SHARED_DIR/logs" "$INSTALL_ROOT/releases"
install -m 0755 "$AGENT_SOURCE" "$RELEASE_DIR/luminitor-agent"
install -m 0755 "$PLUGIN_SOURCE" "$RELEASE_DIR/demo-plugin"
if [ "$FORCE_CONFIG" = "1" ] || [ ! -f "$SHARED_CONFIG" ]; then
    install -m 0644 "$CONFIG_SOURCE" "$SHARED_CONFIG"
fi
ln -sfn "$RELEASE_DIR" "$CURRENT_LINK"
install -m 0644 "$SERVICE_SOURCE" "$SERVICE_TARGET"
systemctl daemon-reload
systemctl enable --now luminitor.service
