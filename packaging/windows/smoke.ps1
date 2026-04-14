param(
    [string]$BaseUrl = "http://127.0.0.1:9466"
)

$ErrorActionPreference = "Stop"

$health = Invoke-RestMethod -Uri "$BaseUrl/healthz"
$snapshot = Invoke-RestMethod -Uri "$BaseUrl/v1/snapshot"

[PSCustomObject]@{
    HealthOk = $health.ok
    LastSnapshotAt = $health.last_snapshot_at
    AgentVersion = $snapshot.agent_version
    ConfigVersion = $snapshot.config_version
    MetricCount = @($snapshot.metrics).Count
} | Format-List | Out-Host
