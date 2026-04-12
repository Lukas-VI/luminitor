$ErrorActionPreference = "Stop"

if (Get-Service -Name "LuminitorAgent" -ErrorAction SilentlyContinue) {
    Stop-Service -Name "LuminitorAgent" -Force -ErrorAction SilentlyContinue
    sc.exe delete LuminitorAgent | Out-Null
}
