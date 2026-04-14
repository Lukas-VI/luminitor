param(
    [string]$BundleRoot = ".",
    [string]$TargetRoot = "C:\Program Files\Luminitor",
    [string]$ConfigRoot = "C:\ProgramData\Luminitor",
    [string]$ServiceName = "LuminitorAgent",
    [string]$DisplayName = "Luminitor Agent",
    [switch]$ForceConfig
)

$ErrorActionPreference = "Stop"

$bundlePath = Resolve-Path $BundleRoot
$bundleBin = Join-Path $bundlePath "bin"
$bundleConfig = Join-Path $bundlePath "config"
$repoTarget = Join-Path $bundlePath "target\release"
$repoExamples = Join-Path $bundlePath "examples\config"

if (Test-Path (Join-Path $bundleBin "luminitor-agent.exe")) {
    $agentSource = Join-Path $bundleBin "luminitor-agent.exe"
    $pluginSource = Join-Path $bundleBin "demo-plugin.exe"
} else {
    $agentSource = Join-Path $repoTarget "luminitor-agent.exe"
    $pluginSource = Join-Path $repoTarget "demo-plugin.exe"
}

if (Test-Path (Join-Path $bundleConfig "luminitor.toml")) {
    $configSource = Join-Path $bundleConfig "luminitor.toml"
} else {
    $configSource = Join-Path $repoExamples "windows-local.toml"
}

if (-not (Test-Path $agentSource)) {
    throw "missing agent binary: $agentSource"
}

if (-not (Test-Path $pluginSource)) {
    throw "missing demo plugin binary: $pluginSource"
}

if (-not (Test-Path $configSource)) {
    throw "missing config template: $configSource"
}

New-Item -ItemType Directory -Force -Path $TargetRoot | Out-Null
New-Item -ItemType Directory -Force -Path $ConfigRoot | Out-Null

Copy-Item $agentSource (Join-Path $TargetRoot "luminitor-agent.exe") -Force
Copy-Item $pluginSource (Join-Path $TargetRoot "demo-plugin.exe") -Force

$installedConfig = Join-Path $ConfigRoot "luminitor.toml"
if ($ForceConfig -or -not (Test-Path $installedConfig)) {
    Copy-Item $configSource $installedConfig -Force
}

if (Get-Service -Name $ServiceName -ErrorAction SilentlyContinue) {
    Stop-Service -Name $ServiceName -Force -ErrorAction SilentlyContinue
    sc.exe delete $ServiceName | Out-Null
    Start-Sleep -Seconds 1
}

New-Service `
    -Name $ServiceName `
    -BinaryPathName "`"$TargetRoot\luminitor-agent.exe`" --config `"$installedConfig`"" `
    -DisplayName $DisplayName `
    -StartupType Automatic

Start-Service -Name $ServiceName

[PSCustomObject]@{
    ServiceName = $ServiceName
    TargetRoot = $TargetRoot
    ConfigPath = $installedConfig
    BundleRoot = $bundlePath
} | Format-List | Out-Host
