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
set -eu
echo '--- PROCESS ---'
ps | grep luminitor-agent | grep -v grep || true
echo '--- HEALTH ---'
curl -fsS http://127.0.0.1:$HttpPort/healthz || wget -qO- http://127.0.0.1:$HttpPort/healthz
echo
echo '--- SNAPSHOT ---'
curl -fsS http://127.0.0.1:$HttpPort/v1/snapshot || wget -qO- http://127.0.0.1:$HttpPort/v1/snapshot
echo
"@
