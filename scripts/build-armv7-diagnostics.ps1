$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$env:CARGO_HOME = Join-Path $root ".cargo-home"

$outputDir = Join-Path $root "dist\busybox-armv7\diagnostics"
New-Item -ItemType Directory -Force -Path $outputDir | Out-Null

@'
#include <stdio.h>
int main(void) {
  puts("probe-c ok");
  return 0;
}
'@ | Set-Content -Path (Join-Path $outputDir "probe-c.c") -NoNewline

Write-Host "Diagnostics manifest:"
Write-Host "- probe-c source: $outputDir\\probe-c.c"
Write-Host "- rust minimal probe: tools/arm-probe"
Write-Host "- rust std probe: tools/arm-probe-std"
Write-Host "- next step: compile via Ubuntu cross host or target-native toolchain"
