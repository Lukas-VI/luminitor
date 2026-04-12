param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$RemoteRoot = "/opt/luminitor",
    [string]$ConfigPath = "examples/config/ubuntu.toml",
    [switch]$InstallRust
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:CARGO_HOME = Join-Path $root ".cargo-home"
$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }
$releaseName = Get-Date -Format "yyyyMMdd-HHmmss"
$localBundle = Join-Path $root "target\deploy-ubuntu"
$localSource = Join-Path $root "dist\source\luminitor-source.tar.gz"

if (-not (Test-Path $localSource)) {
    & "$PSScriptRoot\build-release-bundles.ps1"
}

Remove-Item $localBundle -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $localBundle | Out-Null
Copy-Item $localSource (Join-Path $localBundle "luminitor-source.tar.gz") -Force
Copy-Item $ConfigPath (Join-Path $localBundle "luminitor.toml") -Force
Copy-Item ".\packaging\linux\luminitor.service" (Join-Path $localBundle "luminitor.service") -Force

$remoteReleaseRoot = "$RemoteRoot/releases/$releaseName"
$remoteScript = Join-Path $localBundle "remote-deploy.sh"

$rustInstall = if ($InstallRust) {
@"
if ! command -v cargo >/dev/null 2>&1; then
  curl https://sh.rustup.rs -sSf | sh -s -- -y --profile minimal
fi
"@
} else {
""
}

$remoteScriptTemplate = @'
#!/usr/bin/env bash
set -eu
__RUST_INSTALL__
if [ -f "$HOME/.cargo/env" ]; then
  . "$HOME/.cargo/env"
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo 'cargo not found on remote host; re-run with -InstallRust or preinstall Rust.' >&2
  exit 1
fi
cd "__REMOTE_RELEASE_ROOT__"
tar -xzf luminitor-source.tar.gz
cargo build --release --workspace
if ! id luminitor >/dev/null 2>&1; then
  useradd --system --home /opt/luminitor --shell /usr/sbin/nologin luminitor
fi
mkdir -p "__REMOTE_RELEASE_ROOT__/current" "__REMOTE_ROOT__/shared/logs"
cp target/release/luminitor-agent "__REMOTE_RELEASE_ROOT__/current/luminitor-agent"
cp target/release/demo-plugin "__REMOTE_RELEASE_ROOT__/current/demo-plugin"
cp luminitor.toml "__REMOTE_RELEASE_ROOT__/current/luminitor.toml"
cp luminitor.service "__REMOTE_RELEASE_ROOT__/current/luminitor.service"
chown -R luminitor:luminitor "__REMOTE_ROOT__/shared/logs"
ln -sfn "__REMOTE_RELEASE_ROOT__/current" "__REMOTE_ROOT__/current"
cp "__REMOTE_RELEASE_ROOT__/current/luminitor.service" /etc/systemd/system/luminitor.service
systemctl daemon-reload
systemctl enable --now luminitor.service
'@

$remoteScriptContent = $remoteScriptTemplate.
    Replace("__RUST_INSTALL__", $rustInstall).
    Replace("__REMOTE_RELEASE_ROOT__", $remoteReleaseRoot).
    Replace("__REMOTE_ROOT__", $RemoteRoot)

$remoteScriptContent | Set-Content -Path $remoteScript -NoNewline

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
mkdir -p $RemoteRoot/releases $RemoteRoot/shared/logs $remoteReleaseRoot
"@

Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath (Join-Path $localBundle "luminitor-source.tar.gz") -RemotePath "$remoteReleaseRoot/luminitor-source.tar.gz"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath (Join-Path $localBundle "luminitor.toml") -RemotePath "$remoteReleaseRoot/luminitor.toml"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath (Join-Path $localBundle "luminitor.service") -RemotePath "$remoteReleaseRoot/luminitor.service"
Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $remoteScript -RemotePath "$remoteReleaseRoot/remote-deploy.sh"

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
bash $remoteReleaseRoot/remote-deploy.sh
"@

Write-Host "Ubuntu deployment completed to ${RemoteHost}:$RemoteRoot"
