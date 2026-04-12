param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [int]$HttpPort = 9466
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
python3 - <<'PY'
import json
import urllib.request

health = json.loads(urllib.request.urlopen("http://127.0.0.1:$HttpPort/healthz", timeout=3).read().decode())
snapshot = json.loads(urllib.request.urlopen("http://127.0.0.1:$HttpPort/v1/snapshot", timeout=3).read().decode())
metrics = snapshot.get("metrics", [])

def find_metric(collector, metric):
    for item in metrics:
        if item.get("collector") == collector and item.get("metric") == metric:
            return item.get("value")
    return None

print(json.dumps({
    "ok": health.get("ok", False),
    "last_snapshot_at": health.get("last_snapshot_at"),
    "agent_version": snapshot.get("agent_version"),
    "config_version": snapshot.get("config_version"),
    "cpu_percent": find_metric("system", "cpu.usage_percent"),
    "memory_used_bytes": find_metric("system", "memory.used_bytes"),
    "memory_total_bytes": find_metric("system", "memory.total_bytes"),
    "disk_available_bytes": find_metric("system", "disk.available_bytes"),
}))
PY
"@
