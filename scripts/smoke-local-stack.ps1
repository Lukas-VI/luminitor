$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:CARGO_HOME = Join-Path $root ".cargo-home"

$brokerConfig = Join-Path $root "examples\test\rumqttd.toml"
$captureFile = Join-Path $root "target\mqtt-capture.jsonl"
$agentConfig = Join-Path $root "target\smoke-stack-luminitor.toml"

Copy-Item ".\examples\config\luminitor.toml" $agentConfig -Force
$initial = (Get-Content $agentConfig -Raw).
    Replace("enabled = false", "enabled = true").
    Replace("port = 8883", "port = 1883").
    Replace("tls = true", "tls = false")
Set-Content -Path $agentConfig -Value $initial -NoNewline

cargo build --workspace | Out-Host

$broker = Start-Process -FilePath ".\target\debug\local-mqtt-broker.exe" -ArgumentList "--config", $brokerConfig -WorkingDirectory $root -PassThru
$capture = Start-Process -FilePath ".\target\debug\mqtt-capture.exe" -ArgumentList "--topic", "luminitor/+/+/#", "--count", "4", "--timeout-secs", "30", "--output", $captureFile -WorkingDirectory $root -PassThru
$agent = Start-Process -FilePath ".\target\debug\luminitor-agent.exe" -ArgumentList "--config", $agentConfig -WorkingDirectory $root -PassThru

try {
    Start-Sleep -Seconds 15
    $health1 = Invoke-RestMethod -Uri "http://127.0.0.1:9466/healthz"
    $snapshot1 = Invoke-RestMethod -Uri "http://127.0.0.1:9466/v1/snapshot"

    $updated = (Get-Content $agentConfig -Raw).
        Replace("127.0.0.1:9466", "127.0.0.1:9477").
        Replace("interval_secs = 10", "interval_secs = 5")
    Set-Content -Path $agentConfig -Value $updated -NoNewline

    $reload = Invoke-RestMethod -Method Post -Uri "http://127.0.0.1:9466/v1/reload"
    Start-Sleep -Seconds 8

    $oldPortAlive = $true
    try {
        Invoke-RestMethod -Uri "http://127.0.0.1:9466/healthz" | Out-Null
    }
    catch {
        $oldPortAlive = $false
    }

    $health2 = Invoke-RestMethod -Uri "http://127.0.0.1:9477/healthz"
    $snapshot2 = Invoke-RestMethod -Uri "http://127.0.0.1:9477/v1/snapshot"
    $config2 = Invoke-RestMethod -Uri "http://127.0.0.1:9477/v1/config"

    try {
        if (-not $capture.HasExited) {
            Wait-Process -Id $capture.Id -Timeout 20
        }
    }
    catch {
        # Capture may finish before Wait-Process starts.
    }

    $captures = @()
    if (Test-Path $captureFile) {
        $captures = Get-Content $captureFile | Where-Object { $_.Trim() } | ForEach-Object { $_ | ConvertFrom-Json }
    }

    [PSCustomObject]@{
        InitialHealth = $health1.ok
        InitialMetrics = @($snapshot1.metrics).Count
        ReloadOk = $reload.ok
        OldPortAliveAfterReload = $oldPortAlive
        NewHealth = $health2.ok
        NewMetrics = @($snapshot2.metrics).Count
        NewBind = $config2.http.bind
        NewPluginInterval = $config2.plugins[0].interval_secs
        CapturedMessages = @($captures).Count
        CapturedTopics = @($captures | ForEach-Object { $_.topic } | Select-Object -Unique)
    } | Format-List | Out-Host

    if (-not $health1.ok -or -not $health2.ok -or -not $reload.ok) {
        throw "HTTP smoke validation failed"
    }

    if ($oldPortAlive) {
        throw "Old HTTP port is still alive after reload"
    }

    if (@($captures).Count -lt 2) {
        throw "MQTT capture did not receive enough messages"
    }

    $topics = @($captures | ForEach-Object { $_.topic })
    if ($topics -notcontains "luminitor/factory-a/edge-node-01/status") {
        throw "MQTT capture is missing status topic"
    }

    if (-not ($topics | Where-Object { $_ -like 'luminitor/factory-a/edge-node-01/metrics/*' })) {
        throw "MQTT capture is missing metrics topics"
    }
}
finally {
    foreach ($proc in @($agent, $capture, $broker)) {
        if ($proc -and -not $proc.HasExited) {
            Stop-Process -Id $proc.Id -Force
        }
    }

    foreach ($path in @($agentConfig, $captureFile)) {
        if (Test-Path $path) {
            Remove-Item $path -Force
        }
    }
}
