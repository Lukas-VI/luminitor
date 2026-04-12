$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$cargoDir = Join-Path $root ".cargo"
$configPath = Join-Path $cargoDir "config.toml"
$backupPath = Join-Path $cargoDir "config.toml.before-rsproxy"

New-Item -ItemType Directory -Force -Path $cargoDir | Out-Null
if ((Test-Path $configPath) -and -not (Test-Path $backupPath)) {
    Copy-Item $configPath $backupPath -Force
}

@"
[source.crates-io]
replace-with = "rsproxy-sparse"

[source.rsproxy-sparse]
registry = "sparse+https://rsproxy.cn/index/"
"@ | Set-Content -Path $configPath -NoNewline

Write-Host "Repo-local cargo mirror set to rsproxy."
Write-Host "For rustup in this repo/session, use:"
Write-Host '$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"'
Write-Host '$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"'
