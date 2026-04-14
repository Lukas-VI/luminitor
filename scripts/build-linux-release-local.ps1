param(
    [string]$Target = "x86_64-unknown-linux-gnu",
    [string]$TargetDir = "target\zigbuild"
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:CARGO_HOME = Join-Path $root ".cargo-home"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"

powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "setup-zig-toolchain.ps1")

$zigDir = Get-ChildItem "E:\Tools\luminitor\zig" -Directory | Where-Object { $_.Name -like "zig-x86_64-windows-*" } | Sort-Object Name -Descending | Select-Object -First 1
if (-not $zigDir) {
    throw "zig directory not found under E:\Tools\luminitor\zig"
}

$cargoToolBin = "E:\Tools\luminitor\cargo-tools\bin"
$env:PATH = "$($zigDir.FullName);$cargoToolBin;$env:PATH"

rustup target add $Target | Out-Host
cargo zigbuild --release --target $Target --target-dir $TargetDir -p luminitor-agent -p demo-plugin | Out-Host

[PSCustomObject]@{
    Target = $Target
    TargetDir = (Resolve-Path $TargetDir).Path
    Agent = (Join-Path $root "$TargetDir\$Target\release\luminitor-agent")
    Plugin = (Join-Path $root "$TargetDir\$Target\release\demo-plugin")
} | Format-List | Out-Host
