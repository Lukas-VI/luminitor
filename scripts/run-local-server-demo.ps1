param(
    [int]$DurationSeconds = 0
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:CARGO_HOME = Join-Path $root ".cargo-home"
$targetDir = Join-Path $root "target\server-demo"

$runtime = Join-Path $root "tools\node-red-runtime"
$logDir = Join-Path $root "target\server-demo-logs"
New-Item -ItemType Directory -Force -Path $logDir | Out-Null
$demoConfig = Join-Path $root "target\server-demo-luminitor.toml"
$dashboardConfig = Join-Path $root "examples\dashboard\server-demo.toml"
$nodeRedOut = Join-Path $logDir "nodered.out.log"
$nodeRedErr = Join-Path $logDir "nodered.err.log"
$hubOut = Join-Path $logDir "hub.out.log"
$hubErr = Join-Path $logDir "hub.err.log"
$agentOut = Join-Path $logDir "agent.out.log"
$agentErr = Join-Path $logDir "agent.err.log"

$existing1880 = Get-NetTCPConnection -LocalPort 1880 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($existing1880) { Stop-Process -Id $existing1880.OwningProcess -Force -ErrorAction SilentlyContinue }
$existing9580 = Get-NetTCPConnection -LocalPort 9580 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($existing9580) { Stop-Process -Id $existing9580.OwningProcess -Force -ErrorAction SilentlyContinue }
$existing1883 = Get-NetTCPConnection -LocalPort 1883 -ErrorAction SilentlyContinue | Select-Object -First 1
if ($existing1883) { Stop-Process -Id $existing1883.OwningProcess -Force -ErrorAction SilentlyContinue }

if (-not (Test-Path (Join-Path $runtime "node_modules"))) {
    powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root "scripts\setup-local-nodered-demo.ps1")
}

cargo build -p local-mqtt-broker -p luminitor-agent -p demo-dashboard --target-dir $targetDir | Out-Host

Copy-Item ".\examples\config\luminitor.toml" $demoConfig -Force
$demoRaw = (Get-Content $demoConfig -Raw).
    Replace("enabled = false", "enabled = true").
    Replace("port = 8883", "port = 1883").
    Replace("tls = true", "tls = false")
Set-Content -Path $demoConfig -Value $demoRaw -NoNewline

$broker = Start-Process -FilePath (Join-Path $targetDir "debug\local-mqtt-broker.exe") -ArgumentList "--config", ".\examples\test\rumqttd.toml" -WorkingDirectory $root -PassThru
$nodered = Start-Process -FilePath "npm.cmd" -ArgumentList "run", "start" -WorkingDirectory $runtime -RedirectStandardOutput $nodeRedOut -RedirectStandardError $nodeRedErr -PassThru
$agent = Start-Process -FilePath (Join-Path $targetDir "debug\luminitor-agent.exe") -ArgumentList "--config", $demoConfig -WorkingDirectory $root -RedirectStandardOutput $agentOut -RedirectStandardError $agentErr -PassThru
$hub = Start-Process -FilePath (Join-Path $targetDir "debug\demo-dashboard.exe") -ArgumentList $dashboardConfig -WorkingDirectory $root -RedirectStandardOutput $hubOut -RedirectStandardError $hubErr -PassThru

try {
    Start-Sleep -Seconds 20
    Write-Host "Node-RED: http://127.0.0.1:1880"
    Write-Host "Hub: http://127.0.0.1:9580"
    Invoke-RestMethod -Uri "http://127.0.0.1:1880/luminitor/devices" | ConvertTo-Json -Depth 6 | Out-Host
    Invoke-RestMethod -Uri "http://127.0.0.1:9580/api/dashboard" | ConvertTo-Json -Depth 6 | Out-Host

    if ($DurationSeconds -gt 0) {
        Write-Host "Server demo will stop after $DurationSeconds seconds."
        Start-Sleep -Seconds $DurationSeconds
    } else {
        Write-Host "Server demo is running. Press Ctrl+C to stop."
        while ($true) {
            Start-Sleep -Seconds 5
            foreach ($proc in @($broker, $nodered, $agent, $hub)) {
                if (-not $proc -or $proc.HasExited) {
                    throw "A demo process exited unexpectedly."
                }
            }
        }
    }
}
finally {
    foreach ($proc in @($hub, $agent, $nodered, $broker)) {
        if ($proc -and -not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force
        }
    }

    if (Test-Path $demoConfig) {
        Remove-Item $demoConfig -Force
    }

    Write-Host "Node-RED logs: $nodeRedOut / $nodeRedErr"
    Write-Host "Hub logs: $hubOut / $hubErr"
    Write-Host "Agent logs: $agentOut / $agentErr"
}
