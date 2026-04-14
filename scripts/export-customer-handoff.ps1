param(
    [string]$OutputDir = "dist\customer-handoff"
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "build-release-bundles.ps1")

$handoffRoot = Join-Path $root $OutputDir
$packagesDir = Join-Path $handoffRoot "packages"
$docsDir = Join-Path $handoffRoot "docs"
$configDir = Join-Path $handoffRoot "config"
$scriptsDir = Join-Path $handoffRoot "scripts"

Remove-Item $handoffRoot -Recurse -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Force -Path $packagesDir, $docsDir, $configDir, $scriptsDir | Out-Null

Copy-Item ".\dist\packages\*" $packagesDir -Force
Copy-Item ".\README.md" (Join-Path $docsDir "README.md") -Force
Copy-Item ".\docs\production-pilot.md" (Join-Path $docsDir "PRODUCTION-PILOT.md") -Force
Copy-Item ".\docs\server-demo.md" (Join-Path $docsDir "SERVER-DEMO.md") -Force
Copy-Item ".\examples\config\windows-production-public.toml" (Join-Path $configDir "windows-production-public.toml") -Force
Copy-Item ".\examples\config\ubuntu-x86-production-public.toml" (Join-Path $configDir "ubuntu-x86-production-public.toml") -Force
Copy-Item ".\scripts\run-local-server-demo.ps1" (Join-Path $scriptsDir "run-local-server-demo.ps1") -Force

@"
Luminitor customer handoff

packages/
  Ready-to-distribute archives and SHA256 checksums.
docs/
  Deployment and pilot guides.
config/
  Starter configs for Windows and Ubuntu x86_64.
scripts/
  Local server demo bootstrap for pre-delivery verification.
"@ | Set-Content -Path (Join-Path $handoffRoot "HANDOFF.txt")

[PSCustomObject]@{
    HandoffRoot = (Resolve-Path $handoffRoot).Path
    Packages = (Resolve-Path $packagesDir).Path
} | Format-List | Out-Host
