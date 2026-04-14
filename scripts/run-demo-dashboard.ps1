param(
    [string]$ConfigPath = "examples/dashboard/server-demo.toml"
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:CARGO_HOME = Join-Path $root ".cargo-home"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"

$existing = Get-NetTCPConnection -LocalPort 9580 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($existing) {
    Stop-Process -Id $existing.OwningProcess -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 500
}

$targetDir = Join-Path $root "target\dashboard-live"
cargo build -p demo-dashboard --target-dir $targetDir
& (Join-Path $targetDir "debug\demo-dashboard.exe") $ConfigPath
