$ErrorActionPreference = "Stop"

$targetRoot = "C:\Program Files\Luminitor"
$configRoot = "C:\ProgramData\Luminitor"

New-Item -ItemType Directory -Force -Path $targetRoot | Out-Null
New-Item -ItemType Directory -Force -Path $configRoot | Out-Null

Copy-Item ".\target\release\luminitor-agent.exe" "$targetRoot\luminitor-agent.exe" -Force
Copy-Item ".\examples\config\luminitor.toml" "$configRoot\luminitor.toml" -Force

if (Get-Service -Name "LuminitorAgent" -ErrorAction SilentlyContinue) {
    Stop-Service -Name "LuminitorAgent" -Force
    sc.exe delete LuminitorAgent | Out-Null
}

New-Service `
    -Name "LuminitorAgent" `
    -BinaryPathName "`"$targetRoot\luminitor-agent.exe`" --config `"$configRoot\luminitor.toml`"" `
    -DisplayName "Luminitor Agent" `
    -StartupType Automatic

Start-Service -Name "LuminitorAgent"
