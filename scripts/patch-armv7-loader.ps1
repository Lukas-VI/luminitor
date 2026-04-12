param(
    [Parameter(Mandatory = $true)]
    [string[]]$Path,
    [string]$NewInterpreter = "/lib/ld-linux.so.3"
)

$ErrorActionPreference = "Stop"

function Read-UInt16LE {
    param([byte[]]$Bytes, [int]$Offset)
    return [BitConverter]::ToUInt16($Bytes, $Offset)
}

function Read-UInt32LE {
    param([byte[]]$Bytes, [int]$Offset)
    return [BitConverter]::ToUInt32($Bytes, $Offset)
}

function Read-UInt64LE {
    param([byte[]]$Bytes, [int]$Offset)
    return [BitConverter]::ToUInt64($Bytes, $Offset)
}

foreach ($file in $Path) {
    $resolved = (Resolve-Path $file).Path
    $bytes = [System.IO.File]::ReadAllBytes($resolved)

    if ($bytes.Length -lt 64) {
        throw "$file is too small to be an ELF binary."
    }

    if ($bytes[0] -ne 0x7f -or $bytes[1] -ne 0x45 -or $bytes[2] -ne 0x4c -or $bytes[3] -ne 0x46) {
        throw "$file is not an ELF binary."
    }

    $elfClass = $bytes[4]
    $endianness = $bytes[5]
    if ($endianness -ne 1) {
        throw "$file is not little-endian ELF; unsupported."
    }

    if ($elfClass -eq 1) {
        $phoff = [int](Read-UInt32LE -Bytes $bytes -Offset 28)
        $phentsize = [int](Read-UInt16LE -Bytes $bytes -Offset 42)
        $phnum = [int](Read-UInt16LE -Bytes $bytes -Offset 44)
    }
    elseif ($elfClass -eq 2) {
        $phoff = [int](Read-UInt64LE -Bytes $bytes -Offset 32)
        $phentsize = [int](Read-UInt16LE -Bytes $bytes -Offset 54)
        $phnum = [int](Read-UInt16LE -Bytes $bytes -Offset 56)
    }
    else {
        throw "$file has unsupported ELF class $elfClass."
    }

    $patched = $false
    for ($index = 0; $index -lt $phnum; $index++) {
        $entry = $phoff + ($index * $phentsize)
        $pType = [int](Read-UInt32LE -Bytes $bytes -Offset $entry)
        if ($pType -ne 3) {
            continue
        }

        if ($elfClass -eq 1) {
            $interpOffset = [int](Read-UInt32LE -Bytes $bytes -Offset ($entry + 4))
            $interpSize = [int](Read-UInt32LE -Bytes $bytes -Offset ($entry + 16))
        }
        else {
            $interpOffset = [int](Read-UInt64LE -Bytes $bytes -Offset ($entry + 8))
            $interpSize = [int](Read-UInt64LE -Bytes $bytes -Offset ($entry + 32))
        }

        $newBytes = [System.Text.Encoding]::ASCII.GetBytes($NewInterpreter)
        $needed = $newBytes.Length + 1
        if ($needed -gt $interpSize) {
            throw "$file PT_INTERP is too small for $NewInterpreter"
        }

        for ($i = 0; $i -lt $interpSize; $i++) {
            $bytes[$interpOffset + $i] = 0
        }
        [Array]::Copy($newBytes, 0, $bytes, $interpOffset, $newBytes.Length)
        $bytes[$interpOffset + $newBytes.Length] = 0
        $patched = $true
        break
    }

    if (-not $patched) {
        throw "$file does not contain a PT_INTERP segment."
    }

    [System.IO.File]::WriteAllBytes($resolved, $bytes)
    Write-Host "$file => PT_INTERP patched to $NewInterpreter"
}
