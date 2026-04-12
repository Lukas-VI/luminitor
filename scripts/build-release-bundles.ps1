$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:CARGO_HOME = Join-Path $root ".cargo-home"
$outputRoot = Join-Path $root "dist"
$sourceRoot = Join-Path $outputRoot "source"
$windowsRoot = Join-Path $outputRoot "windows-local"
$ubuntuRoot = Join-Path $outputRoot "ubuntu-x86_64"
$busyboxRoot = Join-Path $outputRoot "busybox-armv7"

Remove-Item $outputRoot -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $sourceRoot, $windowsRoot, $ubuntuRoot, $busyboxRoot | Out-Null

cargo build --release --workspace | Out-Host

$agentExe = Join-Path $root "target\release\luminitor-agent.exe"
$demoExe = Join-Path $root "target\release\demo-plugin.exe"

New-Item -ItemType Directory -Force -Path `
    (Join-Path $windowsRoot "bin"), `
    (Join-Path $windowsRoot "config"), `
    (Join-Path $windowsRoot "scripts"), `
    (Join-Path $ubuntuRoot "config"), `
    (Join-Path $ubuntuRoot "scripts"), `
    (Join-Path $busyboxRoot "config"), `
    (Join-Path $busyboxRoot "scripts") | Out-Null

Copy-Item $agentExe (Join-Path $windowsRoot "bin\luminitor-agent.exe") -Force
Copy-Item $demoExe (Join-Path $windowsRoot "bin\demo-plugin.exe") -Force
Copy-Item ".\examples\config\windows-local.toml" (Join-Path $windowsRoot "config\luminitor.toml") -Force
Copy-Item ".\packaging\windows\install-service.ps1" (Join-Path $windowsRoot "scripts\install-service.ps1") -Force
Copy-Item ".\packaging\windows\uninstall-service.ps1" (Join-Path $windowsRoot "scripts\uninstall-service.ps1") -Force

Copy-Item ".\examples\config\ubuntu.toml" (Join-Path $ubuntuRoot "config\luminitor.toml") -Force
Copy-Item ".\scripts\deploy-ubuntu.ps1" (Join-Path $ubuntuRoot "scripts\deploy-ubuntu.ps1") -Force
Copy-Item ".\scripts\remote-health-check.ps1" (Join-Path $ubuntuRoot "scripts\remote-health-check.ps1") -Force

Copy-Item ".\examples\config\busybox.toml" (Join-Path $busyboxRoot "config\luminitor.toml") -Force
Copy-Item ".\scripts\deploy-busybox.ps1" (Join-Path $busyboxRoot "scripts\deploy-busybox.ps1") -Force
Copy-Item ".\scripts\remote-health-check.ps1" (Join-Path $busyboxRoot "scripts\remote-health-check.ps1") -Force

$tracked = git ls-files
$sourceTarGz = Join-Path $sourceRoot "luminitor-source.tar.gz"
tar -czf $sourceTarGz $tracked
Copy-Item $sourceTarGz (Join-Path $ubuntuRoot "luminitor-source.tar.gz") -Force
Copy-Item $sourceTarGz (Join-Path $busyboxRoot "luminitor-source.tar.gz") -Force

@"
bundle=windows-local
agent=bin/luminitor-agent.exe
plugin=bin/demo-plugin.exe
config=config/luminitor.toml
"@ | Set-Content -Path (Join-Path $windowsRoot "manifest.txt") -NoNewline

@"
bundle=ubuntu-x86_64
mode=remote-build
source=luminitor-source.tar.gz
config=config/luminitor.toml
deploy=scripts/deploy-ubuntu.ps1
"@ | Set-Content -Path (Join-Path $ubuntuRoot "manifest.txt") -NoNewline

@"
bundle=busybox-armv7
mode=external-binary-required
source=luminitor-source.tar.gz
config=config/luminitor.toml
deploy=scripts/deploy-busybox.ps1
"@ | Set-Content -Path (Join-Path $busyboxRoot "manifest.txt") -NoNewline

[PSCustomObject]@{
    DistRoot = $outputRoot
    WindowsBundle = $windowsRoot
    UbuntuBundle = $ubuntuRoot
    BusyboxBundle = $busyboxRoot
} | Format-List | Out-Host
