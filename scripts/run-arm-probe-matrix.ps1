param(
    [Parameter(Mandatory = $true)]
    [string]$RemoteHost,
    [string]$User = "root",
    [int]$Port = 22,
    [string]$KeyPath,
    [string]$Password,
    [string]$HostKey,
    [string]$RemoteRoot = "/opt/luminitor-probes"
)

$ErrorActionPreference = "Stop"

. "$PSScriptRoot\lib\RemoteHelpers.ps1"

$resolvedHostKey = if ($KeyPath) { $null } elseif ($HostKey) { $HostKey } else { Get-HostKeyFingerprint -RemoteHost $RemoteHost }
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

$matrix = @(
    @{ name = "arm-probe"; local = ".\dist\busybox-armv7\bin\arm-probe-armv7"; command = "./arm-probe"; type = "rust-core" },
    @{ name = "demo-plugin"; local = ".\dist\busybox-armv7\bin\demo-plugin-armv7"; command = "./demo-plugin"; type = "rust-std-like" }
)

Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set -eu
mkdir -p $RemoteRoot
"@

$results = @()
foreach ($item in $matrix) {
    if (-not (Test-Path $item.local)) {
        $results += [pscustomobject]@{
            name = $item.name
            type = $item.type
            ok = $false
            reason = "local binary missing"
        }
        continue
    }

    $remotePath = "$RemoteRoot/$($item.name)"
    Copy-ToRemote -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -LocalPath $item.local -RemotePath $remotePath

    $output = Invoke-RemoteCommand -RemoteHost $RemoteHost -User $User -Port $Port -KeyPath $KeyPath -Password $Password -HostKey $resolvedHostKey -Command @"
set +e
chmod +x $remotePath
echo ---STRINGS---
strings $remotePath | grep 'ld-linux' | head -n 5 || true
echo ---RUN---
$($item.command) >/tmp/$($item.name).out 2>/tmp/$($item.name).err
status=\$?
echo EXIT:\$status
echo ---STDERR---
cat /tmp/$($item.name).err 2>/dev/null || true
echo ---DMESG---
dmesg | tail -n 10
"@ 2>&1 | Out-String

    $results += [pscustomobject]@{
        name = $item.name
        type = $item.type
        ok = -not ($output -match 'Segmentation fault')
        reason = $output.Trim()
    }
}

$results | ConvertTo-Json -Depth 5
