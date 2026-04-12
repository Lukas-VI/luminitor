$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:CARGO_HOME = Join-Path $root ".cargo-home"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"

cargo search serde --limit 1 | Out-Host
rustup target list | Select-String "armv7-unknown-linux-gnueabihf" | Select-Object -First 1 | Out-Host
