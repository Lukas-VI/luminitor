param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$RemoteRoot = "/opt/luminitor",
    [string]$OutputDir = "target/remote-logs"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }
$localOutput = Join-Path $root $OutputDir
New-Item -ItemType Directory -Force -Path $localOutput | Out-Null
$remoteArchive = "$RemoteRoot/logs-collect.tar.gz"
$localArchive = Join-Path $localOutput ("logs-" + $RemoteHost.Replace(".", "_") + ".tar.gz")

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
if [ -d $RemoteRoot/shared/logs ]; then
  tar -czf $remoteArchive -C $RemoteRoot/shared logs
elif [ -d $RemoteRoot/logs ]; then
  tar -czf $remoteArchive -C $RemoteRoot logs
else
  mkdir -p $RemoteRoot/empty-logs
  tar -czf $remoteArchive -C $RemoteRoot empty-logs
fi
"@

Copy-FromRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -RemotePath $remoteArchive -LocalPath $localArchive
Write-Host "Collected logs to $localArchive"
