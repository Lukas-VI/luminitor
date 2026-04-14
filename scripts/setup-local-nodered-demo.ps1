$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$runtime = Join-Path $root "tools\node-red-runtime"
$packageJson = Join-Path $runtime "package.json"
if (-not (Test-Path $packageJson)) {
    throw "Node-RED runtime package.json not found at $packageJson"
}

Push-Location $runtime
try {
    if (-not (Test-Path (Join-Path $runtime "node_modules"))) {
        if (Test-Path (Join-Path $runtime "package-lock.json")) {
            & npm.cmd ci
        } else {
            & npm.cmd install
        }
        if ($LASTEXITCODE -ne 0) {
            throw "npm dependency restore failed with exit code $LASTEXITCODE"
        }
    }
}
finally {
    Pop-Location
}

Write-Host "Node-RED runtime prepared at $runtime"
