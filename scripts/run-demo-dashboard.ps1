$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:CARGO_HOME = Join-Path $root ".cargo-home"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"

$targetDir = Join-Path $root "target\dashboard"
cargo run -p demo-dashboard --target-dir $targetDir -- examples/dashboard/devices.toml
