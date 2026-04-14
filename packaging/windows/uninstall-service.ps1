param(
    [string]$ServiceName = "LuminitorAgent",
    [string]$TargetRoot = "C:\Program Files\Luminitor",
    [string]$ConfigRoot = "C:\ProgramData\Luminitor",
    [switch]$RemoveFiles,
    [switch]$RemoveConfig
)

$ErrorActionPreference = "Stop"

if (Get-Service -Name $ServiceName -ErrorAction SilentlyContinue) {
    Stop-Service -Name $ServiceName -Force -ErrorAction SilentlyContinue
    sc.exe delete $ServiceName | Out-Null
    Start-Sleep -Seconds 1
}

if ($RemoveFiles -and (Test-Path $TargetRoot)) {
    Remove-Item $TargetRoot -Recurse -Force
}

if ($RemoveConfig -and (Test-Path $ConfigRoot)) {
    Remove-Item $ConfigRoot -Recurse -Force
}
