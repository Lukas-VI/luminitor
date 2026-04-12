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
    [string]$ConfigPath = "examples/config/h3-ubuntu.toml"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

if (-not $AgentBinaryPath -or -not $PluginBinaryPath) {
    throw "H3 Ubuntu deployment requires -AgentBinaryPath and -PluginBinaryPath."
}

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
mkdir -p $RemoteRoot/current $RemoteRoot/shared/logs
if ! id luminitor >/dev/null 2>&1; then
  useradd --system --home $RemoteRoot --shell /usr/sbin/nologin luminitor || true
fi
"@

Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $AgentBinaryPath -RemotePath "$RemoteRoot/current/luminitor-agent"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $PluginBinaryPath -RemotePath "$RemoteRoot/current/demo-plugin"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $ConfigPath -RemotePath "$RemoteRoot/current/luminitor.toml"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath ".\packaging\linux\luminitor.service" -RemotePath "$RemoteRoot/current/luminitor.service"

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
chmod +x $RemoteRoot/current/luminitor-agent $RemoteRoot/current/demo-plugin
cp $RemoteRoot/current/luminitor.service /etc/systemd/system/luminitor.service
chown -R luminitor:luminitor $RemoteRoot/shared/logs || true
systemctl daemon-reload
systemctl enable --now luminitor.service
"@

Write-Host "H3 Ubuntu deployment completed to ${RemoteHost}:$RemoteRoot"
