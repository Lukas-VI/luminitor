$ErrorActionPreference = "Stop"

function Get-PortableToolRoot {
    return "E:\Tools\luminitor"
}

function Assert-ExternalSuccess {
    param(
        [Parameter(Mandatory = $true)]
        [string]$Operation
    )

    if ($LASTEXITCODE -ne 0) {
        throw "$Operation failed with exit code $LASTEXITCODE."
    }
}

function Get-PlinkPath {
    $portable = Join-Path (Get-PortableToolRoot) "putty\plink.exe"
    if (Test-Path $portable) {
        return $portable
    }

    $cmd = Get-Command plink.exe -ErrorAction SilentlyContinue
    if ($cmd) {
        return $cmd.Source
    }

    return $null
}

function Get-PscpPath {
    $portable = Join-Path (Get-PortableToolRoot) "putty\pscp.exe"
    if (Test-Path $portable) {
        return $portable
    }

    $cmd = Get-Command pscp.exe -ErrorAction SilentlyContinue
    if ($cmd) {
        return $cmd.Source
    }

    return $null
}

function Get-SshPath {
    $cmd = Get-Command ssh.exe -ErrorAction SilentlyContinue
    if ($cmd) {
        return $cmd.Source
    }

    return $null
}

function Get-ScpPath {
    $cmd = Get-Command scp.exe -ErrorAction SilentlyContinue
    if ($cmd) {
        return $cmd.Source
    }

    return $null
}

function Get-RemoteAuthMode {
    param(
        [string]$KeyPath,
        [string]$Password
    )

    if ($KeyPath) {
        return "key"
    }

    if ($Password) {
        return "password"
    }

    throw "Either -KeyPath or -Password is required."
}

function Get-HostKeyFingerprint {
    param(
        [Parameter(Mandatory = $true)]
        [string]$RemoteHost
    )

    $scan = & ssh-keyscan.exe -t ed25519 $RemoteHost 2>$null
    if (-not $scan) {
        $scan = & ssh-keyscan.exe $RemoteHost 2>$null
    }

    if (-not $scan) {
        throw "Unable to retrieve SSH host key from $RemoteHost."
    }

    $tmp = Join-Path $env:TEMP ("luminitor-hostkey-" + [guid]::NewGuid().ToString() + ".pub")
    try {
        Set-Content -Path $tmp -Value $scan -NoNewline
        $fingerprint = (& ssh-keygen.exe -lf $tmp | Select-Object -First 1)
        if (-not $fingerprint) {
            throw "Unable to compute host key fingerprint for $RemoteHost."
        }
        return (($fingerprint -split "\s+")[1]).Trim()
    }
    finally {
        if (Test-Path $tmp) {
            Remove-Item $tmp -Force
        }
    }
}

function Invoke-RemoteCommand {
    param(
        [Parameter(Mandatory = $true)]
        [string]$RemoteHost,
        [Parameter(Mandatory = $true)]
        [string]$User,
        [Parameter(Mandatory = $true)]
        [string]$Command,
        [int]$Port = 22,
        [string]$KeyPath,
        [string]$Password,
        [string]$HostKey
    )

    $mode = Get-RemoteAuthMode -KeyPath $KeyPath -Password $Password

    if ($mode -eq "key") {
        $ssh = Get-SshPath
        if (-not $ssh) {
            throw "ssh.exe not found."
        }

        & $ssh `
            -o StrictHostKeyChecking=no `
            -o UserKnownHostsFile=NUL `
            -o ConnectTimeout=8 `
            -i $KeyPath `
            -p $Port `
            "$User@$RemoteHost" `
            $Command
        Assert-ExternalSuccess -Operation "ssh remote command"
        return
    }

    $plink = Get-PlinkPath
    if (-not $plink) {
        throw "plink.exe not found. Install portable PuTTY tools under E:\Tools\luminitor\putty."
    }

    if (-not $HostKey) {
        $HostKey = Get-HostKeyFingerprint -RemoteHost $RemoteHost
    }

    & $plink `
        -ssh `
        -batch `
        -P $Port `
        -pw $Password `
        -hostkey $HostKey `
        "$User@$RemoteHost" `
        $Command
    Assert-ExternalSuccess -Operation "plink remote command"
}

function Copy-ToRemote {
    param(
        [Parameter(Mandatory = $true)]
        [string]$RemoteHost,
        [Parameter(Mandatory = $true)]
        [string]$User,
        [Parameter(Mandatory = $true)]
        [string]$LocalPath,
        [Parameter(Mandatory = $true)]
        [string]$RemotePath,
        [int]$Port = 22,
        [string]$KeyPath,
        [string]$Password,
        [string]$HostKey
    )

    $mode = Get-RemoteAuthMode -KeyPath $KeyPath -Password $Password

    if ($mode -eq "key") {
        $scp = Get-ScpPath
        if (-not $scp) {
            throw "scp.exe not found."
        }

        & $scp `
            -o StrictHostKeyChecking=no `
            -o UserKnownHostsFile=NUL `
            -i $KeyPath `
            -P $Port `
            $LocalPath `
            "${User}@${RemoteHost}:$RemotePath"
        Assert-ExternalSuccess -Operation "scp upload"
        return
    }

    $pscp = Get-PscpPath
    if (-not $pscp) {
        throw "pscp.exe not found. Install portable PuTTY tools under E:\Tools\luminitor\putty."
    }

    if (-not $HostKey) {
        $HostKey = Get-HostKeyFingerprint -RemoteHost $RemoteHost
    }

    & $pscp `
        -batch `
        -P $Port `
        -pw $Password `
        -hostkey $HostKey `
        $LocalPath `
        "${User}@${RemoteHost}:$RemotePath"
    Assert-ExternalSuccess -Operation "pscp upload"
}

function Copy-FromRemote {
    param(
        [Parameter(Mandatory = $true)]
        [string]$RemoteHost,
        [Parameter(Mandatory = $true)]
        [string]$User,
        [Parameter(Mandatory = $true)]
        [string]$RemotePath,
        [Parameter(Mandatory = $true)]
        [string]$LocalPath,
        [int]$Port = 22,
        [string]$KeyPath,
        [string]$Password,
        [string]$HostKey
    )

    $mode = Get-RemoteAuthMode -KeyPath $KeyPath -Password $Password

    if ($mode -eq "key") {
        $scp = Get-ScpPath
        if (-not $scp) {
            throw "scp.exe not found."
        }

        & $scp `
            -o StrictHostKeyChecking=no `
            -o UserKnownHostsFile=NUL `
            -i $KeyPath `
            -P $Port `
            "${User}@${RemoteHost}:$RemotePath" `
            $LocalPath
        Assert-ExternalSuccess -Operation "scp download"
        return
    }

    $pscp = Get-PscpPath
    if (-not $pscp) {
        throw "pscp.exe not found. Install portable PuTTY tools under E:\Tools\luminitor\putty."
    }

    if (-not $HostKey) {
        $HostKey = Get-HostKeyFingerprint -RemoteHost $RemoteHost
    }

    & $pscp `
        -batch `
        -P $Port `
        -pw $Password `
        -hostkey $HostKey `
        "${User}@${RemoteHost}:$RemotePath" `
        $LocalPath
    Assert-ExternalSuccess -Operation "pscp download"
}
