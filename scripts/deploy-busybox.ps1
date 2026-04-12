param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$RemoteRoot = "/opt/luminitor",
    [string]$AgentBinaryPath,
    [string]$PluginBinaryPath,
    [string]$ConfigPath = "examples/config/busybox.toml"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $AgentBinaryPath -or -not $PluginBinaryPath) {
    throw "BusyBox deployment requires -AgentBinaryPath and -PluginBinaryPath."
}

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }
$remoteRootResolved = $RemoteRoot

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
uname -a
mkdir -p $remoteRootResolved/logs
test -d $remoteRootResolved
"@

Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $AgentBinaryPath -RemotePath "$remoteRootResolved/luminitor-agent"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $PluginBinaryPath -RemotePath "$remoteRootResolved/demo-plugin"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $ConfigPath -RemotePath "$remoteRootResolved/luminitor.toml"

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
chmod +x $remoteRootResolved/luminitor-agent $remoteRootResolved/demo-plugin
cd $remoteRootResolved
nohup ./luminitor-agent --config ./luminitor.toml > ./logs/stdout.log 2> ./logs/stderr.log &
"@

Write-Host "BusyBox deployment completed to ${RemoteHost}:$remoteRootResolved"
