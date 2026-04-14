#!/usr/bin/env sh
set -eu

BASE_URL="${LUMINITOR_BASE_URL:-http://127.0.0.1:9466}"

echo '--- HEALTH ---'
curl -fsS "$BASE_URL/healthz" || wget -qO- "$BASE_URL/healthz"
echo
echo '--- SNAPSHOT ---'
curl -fsS "$BASE_URL/v1/snapshot" || wget -qO- "$BASE_URL/v1/snapshot"
echo
