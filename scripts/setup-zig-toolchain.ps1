param(
    [string]$ToolsRoot = "E:\Tools\luminitor",
    [string]$ZigVersion = "0.15.2",
    [string]$CargoToolRoot = "E:\Tools\luminitor\cargo-tools"
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root
$env:CARGO_HOME = Join-Path $root ".cargo-home"
$env:RUSTUP_DIST_SERVER = "https://rsproxy.cn"
$env:RUSTUP_UPDATE_ROOT = "https://rsproxy.cn/rustup"

$zigRoot = Join-Path $ToolsRoot "zig"
$zigDir = Join-Path $zigRoot "zig-x86_64-windows-$ZigVersion"
$zigExe = Join-Path $zigDir "zig.exe"

New-Item -ItemType Directory -Force -Path $ToolsRoot, $zigRoot, $CargoToolRoot | Out-Null

if (-not (Test-Path $zigExe)) {
    $zipPath = Join-Path $zigRoot "zig-x86_64-windows-$ZigVersion.zip"
    $zigUrl = "https://ziglang.org/download/$ZigVersion/zig-x86_64-windows-$ZigVersion.zip"
    Invoke-WebRequest -Uri $zigUrl -OutFile $zipPath
    Expand-Archive -Path $zipPath -DestinationPath $zigRoot -Force
}

$cargoZigbuildExe = Join-Path $CargoToolRoot "bin\cargo-zigbuild.exe"
if (-not (Test-Path $cargoZigbuildExe)) {
    cargo install cargo-zigbuild --root $CargoToolRoot
}

[PSCustomObject]@{
    ZigExe = $zigExe
    CargoZigbuildExe = $cargoZigbuildExe
    CargoHome = $env:CARGO_HOME
} | Format-List | Out-Host
