$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:CARGO_HOME = Join-Path $root ".cargo-home"

cargo build --release --workspace | Out-Host

& ".\packaging\windows\install-service.ps1"
try {
    Start-Sleep -Seconds 5
    Invoke-RestMethod -Uri "http://127.0.0.1:9466/healthz" | Format-List | Out-Host
}
finally {
    & ".\packaging\windows\uninstall-service.ps1"
}
