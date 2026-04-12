$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$cargoDir = Join-Path $root ".cargo"
$configPath = Join-Path $cargoDir "config.toml"
$backupPath = Join-Path $cargoDir "config.toml.before-rsproxy"

if (Test-Path $backupPath) {
    Copy-Item $backupPath $configPath -Force
    Remove-Item $backupPath -Force
    Write-Host "Repo-local cargo mirror restored from backup."
} elseif (Test-Path $configPath) {
    Remove-Item $configPath -Force
    Write-Host "Repo-local cargo config removed."
} else {
    Write-Host "No repo-local cargo mirror config to restore."
}
