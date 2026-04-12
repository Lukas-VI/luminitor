#!/usr/bin/env sh
set -eu

install -d /opt/luminitor/current /opt/luminitor/shared/logs
install -m 0755 ./target/release/luminitor-agent /opt/luminitor/current/luminitor-agent
install -m 0755 ./target/release/demo-plugin /opt/luminitor/current/demo-plugin
install -m 0644 ./examples/config/ubuntu.toml /opt/luminitor/current/luminitor.toml
install -m 0644 ./packaging/linux/luminitor.service /etc/systemd/system/luminitor.service
systemctl daemon-reload
systemctl enable --now luminitor.service
