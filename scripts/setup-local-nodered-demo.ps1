$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$runtime = Join-Path $root "tools\node-red-runtime"
$packageJson = Join-Path $runtime "package.json"
if (-not (Test-Path $packageJson)) {
    throw "Node-RED runtime package.json not found at $packageJson"
}

$runtimePattern = ($runtime -replace '\\', '\\')
$runtimeProcesses = Get-CimInstance Win32_Process |
    Where-Object {
        $_.Name -eq "node.exe" -and
        $_.CommandLine -and
        $_.CommandLine -like "*node-red*red.js*" -and
        $_.CommandLine -like "*$runtimePattern*"
    }
foreach ($process in $runtimeProcesses) {
    Stop-Process -Id $process.ProcessId -Force -ErrorAction SilentlyContinue
}

$existing1880 = Get-NetTCPConnection -LocalPort 1880 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($existing1880) {
    Stop-Process -Id $existing1880.OwningProcess -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 1
}

Push-Location $runtime
try {
    if (Test-Path (Join-Path $runtime "package-lock.json")) {
        & npm.cmd ci
    } else {
        & npm.cmd install
    }
    if ($LASTEXITCODE -ne 0) {
        throw "npm dependency restore failed with exit code $LASTEXITCODE"
    }
}
finally {
    Pop-Location
}

Write-Host "Node-RED runtime prepared at $runtime"
