$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$cargoConfig = Join-Path $root ".cargo\config.toml"
$rustupDist = $env:RUSTUP_DIST_SERVER
$rustupUpdate = $env:RUSTUP_UPDATE_ROOT

[PSCustomObject]@{
    CargoConfigExists = Test-Path $cargoConfig
    CargoConfigPath = $cargoConfig
    CargoConfig = if (Test-Path $cargoConfig) { Get-Content $cargoConfig -Raw } else { "" }
    RustupDistServer = $rustupDist
    RustupUpdateRoot = $rustupUpdate
    CargoPath = (Get-Command cargo -ErrorAction SilentlyContinue).Source
    RustupPath = (Get-Command rustup -ErrorAction SilentlyContinue).Source
} | Format-List
