param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$ZigVersion = "0.15.2"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }

$remoteScript = @'
set -eu
if [ -f "$HOME/.cargo/env" ]; then
  . "$HOME/.cargo/env"
fi
if ! command -v rustup >/dev/null 2>&1; then
  curl https://sh.rustup.rs -sSf | sh -s -- -y --profile minimal
  . "$HOME/.cargo/env"
fi
rustup target add armv7-unknown-linux-gnueabihf
mkdir -p /opt/luminitor-cross/tools
if [ ! -d /opt/luminitor-cross/tools/zig-x86_64-linux-__ZIG_VERSION__ ]; then
  curl -L --fail --retry 3 -o /opt/luminitor-cross/tools/zig.tar.xz https://ziglang.org/download/__ZIG_VERSION__/zig-x86_64-linux-__ZIG_VERSION__.tar.xz
  tar -xf /opt/luminitor-cross/tools/zig.tar.xz -C /opt/luminitor-cross/tools
fi
export PATH="/opt/luminitor-cross/tools/zig-x86_64-linux-__ZIG_VERSION__:$HOME/.cargo/bin:$PATH"
if ! command -v cargo-zigbuild >/dev/null 2>&1; then
  cargo install cargo-zigbuild --locked
fi
/opt/luminitor-cross/tools/zig-x86_64-linux-__ZIG_VERSION__/zig version
rustup target list --installed | grep armv7-unknown-linux-gnueabihf
cargo-zigbuild --version
'@

$command = $remoteScript.Replace("__ZIG_VERSION__", $ZigVersion)

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command $command
