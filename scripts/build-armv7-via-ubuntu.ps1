param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$RemoteRoot = "/opt/luminitor-cross",
    [string]$LocalOutputDir = "dist/busybox-armv7/bin",
    [string]$ZigVersion = "0.15.2"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }
$sourceArchive = Join-Path $root "dist\source\luminitor-source.tar.gz"
if (-not (Test-Path $sourceArchive)) {
    & "$PSScriptRoot\build-release-bundles.ps1"
}

$stamp = Get-Date -Format "yyyyMMdd-HHmmss"
$remoteBuildRoot = "$RemoteRoot/builds/$stamp"
$localStage = Join-Path $root "target\armv7-cross"
$localOutput = Join-Path $root $LocalOutputDir
New-Item -ItemType Directory -Force -Path $localStage, $localOutput | Out-Null

$remoteBuildScript = Join-Path $localStage "remote-build-armv7.sh"
@'
#!/usr/bin/env bash
set -eu
if [ -f "$HOME/.cargo/env" ]; then
  . "$HOME/.cargo/env"
fi
export PATH="/opt/luminitor-cross/tools/zig-x86_64-linux-__ZIG_VERSION__:$HOME/.cargo/bin:$PATH"
cd "__REMOTE_BUILD_ROOT__"
tar -xzf luminitor-source.tar.gz
export RUSTFLAGS="-C link-arg=-Wl,--dynamic-linker=/lib/ld-linux.so.3"
cargo zigbuild --release --target armv7-unknown-linux-gnueabihf.2.25 -p luminitor-agent -p demo-plugin
'@.
    Replace("__REMOTE_BUILD_ROOT__", $remoteBuildRoot).
    Replace("__ZIG_VERSION__", $ZigVersion) | Set-Content -Path $remoteBuildScript -NoNewline

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
mkdir -p $RemoteRoot/builds $remoteBuildRoot
"@

Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $sourceArchive -RemotePath "$remoteBuildRoot/luminitor-source.tar.gz"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $remoteBuildScript -RemotePath "$remoteBuildRoot/remote-build-armv7.sh"

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
bash $remoteBuildRoot/remote-build-armv7.sh
"@

$agentLocal = Join-Path $localOutput "luminitor-agent-armv7"
$pluginLocal = Join-Path $localOutput "demo-plugin-armv7"
Copy-FromRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -RemotePath "$remoteBuildRoot/target/armv7-unknown-linux-gnueabihf/release/luminitor-agent" -LocalPath $agentLocal
Copy-FromRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -RemotePath "$remoteBuildRoot/target/armv7-unknown-linux-gnueabihf/release/demo-plugin" -LocalPath $pluginLocal

Write-Host "ARMv7 artifacts downloaded to $localOutput"
