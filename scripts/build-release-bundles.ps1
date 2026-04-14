$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:CARGO_HOME = Join-Path $root ".cargo-home"
$outputRoot = Join-Path $root "dist"
$sourceRoot = Join-Path $outputRoot "source"
$windowsRoot = Join-Path $outputRoot "windows-local"
$windowsPublicRoot = Join-Path $outputRoot "windows-production"
$ubuntuRoot = Join-Path $outputRoot "ubuntu-x86_64"
$ubuntuPublicRoot = Join-Path $outputRoot "ubuntu-x86_64-production"
$busyboxRoot = Join-Path $outputRoot "busybox-armv7"

Remove-Item $outputRoot -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $sourceRoot, $windowsRoot, $windowsPublicRoot, $ubuntuRoot, $ubuntuPublicRoot, $busyboxRoot | Out-Null

cargo build --release --workspace | Out-Host
powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "build-linux-release-local.ps1")

$agentExe = Join-Path $root "target\release\luminitor-agent.exe"
$demoExe = Join-Path $root "target\release\demo-plugin.exe"
$linuxAgent = Join-Path $root "target\zigbuild\x86_64-unknown-linux-gnu\release\luminitor-agent"
$linuxPlugin = Join-Path $root "target\zigbuild\x86_64-unknown-linux-gnu\release\demo-plugin"

New-Item -ItemType Directory -Force -Path `
    (Join-Path $windowsRoot "bin"), `
    (Join-Path $windowsRoot "config"), `
    (Join-Path $windowsRoot "scripts"), `
    (Join-Path $windowsPublicRoot "bin"), `
    (Join-Path $windowsPublicRoot "config"), `
    (Join-Path $windowsPublicRoot "scripts"), `
    (Join-Path $ubuntuRoot "bin"), `
    (Join-Path $ubuntuRoot "config"), `
    (Join-Path $ubuntuRoot "scripts"), `
    (Join-Path $ubuntuPublicRoot "bin"), `
    (Join-Path $ubuntuPublicRoot "config"), `
    (Join-Path $ubuntuPublicRoot "scripts"), `
    (Join-Path $busyboxRoot "config"), `
    (Join-Path $busyboxRoot "scripts") | Out-Null

Copy-Item $agentExe (Join-Path $windowsRoot "bin\luminitor-agent.exe") -Force
Copy-Item $demoExe (Join-Path $windowsRoot "bin\demo-plugin.exe") -Force
Copy-Item ".\examples\config\windows-local.toml" (Join-Path $windowsRoot "config\luminitor.toml") -Force
Copy-Item ".\packaging\windows\install-service.ps1" (Join-Path $windowsRoot "scripts\install-service.ps1") -Force
Copy-Item ".\packaging\windows\uninstall-service.ps1" (Join-Path $windowsRoot "scripts\uninstall-service.ps1") -Force
Copy-Item ".\packaging\windows\smoke.ps1" (Join-Path $windowsRoot "scripts\smoke.ps1") -Force

Copy-Item $agentExe (Join-Path $windowsPublicRoot "bin\luminitor-agent.exe") -Force
Copy-Item $demoExe (Join-Path $windowsPublicRoot "bin\demo-plugin.exe") -Force
Copy-Item ".\examples\config\windows-production-public.toml" (Join-Path $windowsPublicRoot "config\luminitor.toml") -Force
Copy-Item ".\packaging\windows\install-service.ps1" (Join-Path $windowsPublicRoot "scripts\install-service.ps1") -Force
Copy-Item ".\packaging\windows\uninstall-service.ps1" (Join-Path $windowsPublicRoot "scripts\uninstall-service.ps1") -Force
Copy-Item ".\packaging\windows\smoke.ps1" (Join-Path $windowsPublicRoot "scripts\smoke.ps1") -Force
Copy-Item ".\docs\production-pilot.md" (Join-Path $windowsPublicRoot "PRODUCTION-PILOT.md") -Force

Copy-Item $linuxAgent (Join-Path $ubuntuRoot "bin\luminitor-agent") -Force
Copy-Item $linuxPlugin (Join-Path $ubuntuRoot "bin\demo-plugin") -Force
Copy-Item ".\examples\config\ubuntu.toml" (Join-Path $ubuntuRoot "config\luminitor.toml") -Force
Copy-Item ".\packaging\linux\install.sh" (Join-Path $ubuntuRoot "scripts\install.sh") -Force
Copy-Item ".\packaging\linux\rollback.sh" (Join-Path $ubuntuRoot "scripts\rollback.sh") -Force
Copy-Item ".\packaging\linux\smoke.sh" (Join-Path $ubuntuRoot "scripts\smoke.sh") -Force
Copy-Item ".\packaging\linux\uninstall.sh" (Join-Path $ubuntuRoot "scripts\uninstall.sh") -Force
Copy-Item ".\packaging\linux\luminitor.service" (Join-Path $ubuntuRoot "scripts\luminitor.service") -Force
Copy-Item ".\scripts\remote-health-check.ps1" (Join-Path $ubuntuRoot "scripts\remote-health-check.ps1") -Force

Copy-Item $linuxAgent (Join-Path $ubuntuPublicRoot "bin\luminitor-agent") -Force
Copy-Item $linuxPlugin (Join-Path $ubuntuPublicRoot "bin\demo-plugin") -Force
Copy-Item ".\examples\config\ubuntu-x86-production-public.toml" (Join-Path $ubuntuPublicRoot "config\luminitor.toml") -Force
Copy-Item ".\packaging\linux\install.sh" (Join-Path $ubuntuPublicRoot "scripts\install.sh") -Force
Copy-Item ".\packaging\linux\rollback.sh" (Join-Path $ubuntuPublicRoot "scripts\rollback.sh") -Force
Copy-Item ".\packaging\linux\smoke.sh" (Join-Path $ubuntuPublicRoot "scripts\smoke.sh") -Force
Copy-Item ".\packaging\linux\uninstall.sh" (Join-Path $ubuntuPublicRoot "scripts\uninstall.sh") -Force
Copy-Item ".\packaging\linux\luminitor.service" (Join-Path $ubuntuPublicRoot "scripts\luminitor.service") -Force
Copy-Item ".\scripts\remote-health-check.ps1" (Join-Path $ubuntuPublicRoot "scripts\remote-health-check.ps1") -Force
Copy-Item ".\docs\production-pilot.md" (Join-Path $ubuntuPublicRoot "PRODUCTION-PILOT.md") -Force

Copy-Item ".\examples\config\busybox.toml" (Join-Path $busyboxRoot "config\luminitor.toml") -Force
Copy-Item ".\scripts\deploy-busybox.ps1" (Join-Path $busyboxRoot "scripts\deploy-busybox.ps1") -Force
Copy-Item ".\scripts\remote-health-check.ps1" (Join-Path $busyboxRoot "scripts\remote-health-check.ps1") -Force

$tracked = git ls-files | Where-Object { Test-Path (Join-Path $root $_) }
$sourceTarGz = Join-Path $sourceRoot "luminitor-source.tar.gz"
tar -czf $sourceTarGz $tracked
Copy-Item $sourceTarGz (Join-Path $ubuntuRoot "luminitor-source.tar.gz") -Force
Copy-Item $sourceTarGz (Join-Path $ubuntuPublicRoot "luminitor-source.tar.gz") -Force
Copy-Item $sourceTarGz (Join-Path $busyboxRoot "luminitor-source.tar.gz") -Force

@"
bundle=windows-local
agent=bin/luminitor-agent.exe
plugin=bin/demo-plugin.exe
config=config/luminitor.toml
smoke=scripts/smoke.ps1
"@ | Set-Content -Path (Join-Path $windowsRoot "manifest.txt") -NoNewline

@"
bundle=windows-production
agent=bin/luminitor-agent.exe
plugin=bin/demo-plugin.exe
config=config/luminitor.toml
mode=customer-pilot
smoke=scripts/smoke.ps1
"@ | Set-Content -Path (Join-Path $windowsPublicRoot "manifest.txt") -NoNewline

@"
bundle=ubuntu-x86_64
mode=prebuilt
agent=bin/luminitor-agent
plugin=bin/demo-plugin
config=config/luminitor.toml
install=scripts/install.sh
smoke=scripts/smoke.sh
uninstall=scripts/uninstall.sh
"@ | Set-Content -Path (Join-Path $ubuntuRoot "manifest.txt") -NoNewline

@"
bundle=ubuntu-x86_64-production
mode=prebuilt
agent=bin/luminitor-agent
plugin=bin/demo-plugin
config=config/luminitor.toml
install=scripts/install.sh
smoke=scripts/smoke.sh
uninstall=scripts/uninstall.sh
"@ | Set-Content -Path (Join-Path $ubuntuPublicRoot "manifest.txt") -NoNewline

@"
bundle=busybox-armv7
mode=external-binary-required
source=luminitor-source.tar.gz
config=config/luminitor.toml
deploy=scripts/deploy-busybox.ps1
"@ | Set-Content -Path (Join-Path $busyboxRoot "manifest.txt") -NoNewline

$packagesRoot = Join-Path $outputRoot "packages"
New-Item -ItemType Directory -Force -Path $packagesRoot | Out-Null

$windowsZip = Join-Path $packagesRoot "luminitor-windows-production.zip"
$ubuntuTar = Join-Path $packagesRoot "luminitor-ubuntu-x86_64-production.tar.gz"
$busyboxTar = Join-Path $packagesRoot "luminitor-busybox-armv7-diagnostics.tar.gz"

Compress-Archive -Path (Join-Path $windowsPublicRoot "*") -DestinationPath $windowsZip -Force
tar -czf $ubuntuTar -C $ubuntuPublicRoot .
tar -czf $busyboxTar -C $busyboxRoot .

$checksumLines = @()
foreach ($artifact in @($windowsZip, $ubuntuTar, $busyboxTar)) {
    $hash = Get-FileHash $artifact -Algorithm SHA256
    $checksumLines += "$($hash.Hash.ToLower())  $([System.IO.Path]::GetFileName($artifact))"
}
$checksumLines | Set-Content -Path (Join-Path $packagesRoot "SHA256SUMS.txt") -NoNewline

[PSCustomObject]@{
    DistRoot = $outputRoot
    WindowsBundle = $windowsRoot
    WindowsProductionBundle = $windowsPublicRoot
    UbuntuBundle = $ubuntuRoot
    UbuntuProductionBundle = $ubuntuPublicRoot
    BusyboxBundle = $busyboxRoot
    Packages = $packagesRoot
} | Format-List | Out-Host
