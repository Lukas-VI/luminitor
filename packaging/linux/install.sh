#!/usr/bin/env sh
set -eu

install -d /opt/luminitor /etc/luminitor
install -m 0755 ./target/release/luminitor-agent /opt/luminitor/luminitor-agent
install -m 0644 ./examples/config/luminitor.toml /etc/luminitor/luminitor.toml
install -m 0644 ./packaging/linux/luminitor.service /etc/systemd/system/luminitor.service
systemctl daemon-reload
systemctl enable --now luminitor.service
