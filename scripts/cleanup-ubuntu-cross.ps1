param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$RemoteRoot = "/opt/luminitor-cross"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
rm -rf $RemoteRoot/builds/* || true
rm -rf /root/.cache/zig /root/.cache/cargo-zigbuild || true
find /root/.cargo/registry/cache -type f -name '*.crate' -delete 2>/dev/null || true
find /opt/luminitor/releases -maxdepth 2 -type d -name target -prune -exec rm -rf {} + 2>/dev/null || true
df -h /
"@
