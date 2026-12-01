# Crea la clave de firma de actualizaciones (ECDSA P-256 con .NET/CNG).
# La privada queda en %USERPROFILE%\.dokka\firma\dokka-update.key (blob
# EccPrivateBlob) y NUNCA dentro del repo. La publica (64 bytes X||Y, sin la
# cabecera de 8 del blob publico) va a
# crates\platform\dokka-win-update\src\public_key.bin.
# No sobrescribe una privada existente: si la privada existe y falta la
# publica o no coincide, la regenera desde la privada. No imprime la clave.
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$privatePath = Join-Path $env:USERPROFILE '.dokka\firma\dokka-update.key'
$publicPath = Join-Path $root 'crates\platform\dokka-win-update\src\public_key.bin'

function Fail($message) {
    Write-Error $message
    exit 1
}

# 64 bytes X||Y desde un CngKey abierto (sin la cabecera de 8 del blob).
function Get-PublicRaw($key) {
    $blob = $key.Export([System.Security.Cryptography.CngKeyBlobFormat]::EccPublicBlob)
    if ($blob.Length -ne 72) {
        Fail 'El blob publico no tiene el tamano esperado (72 bytes).'
    }
    $raw = New-Object byte[] 64
    [Array]::Copy($blob, 8, $raw, 0, 64)
    return $raw
}

function Same-Bytes($first, $second) {
    if ($first.Length -ne $second.Length) { return $false }
    for ($i = 0; $i -lt $first.Length; $i++) {
        if ($first[$i] -ne $second[$i]) { return $false }
    }
    return $true
}

function Import-PrivateKey($bytes) {
    try {
        return [System.Security.Cryptography.CngKey]::Import(
            $bytes,
            [System.Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)
    } catch {
        Fail "No se pudo leer la clave privada: $_"
        return $null
    }
}

if (Test-Path $privatePath) {
    Write-Host 'La clave privada ya existe: no se crea una nueva.'
    $privateBytes = [IO.File]::ReadAllBytes($privatePath)
    $key = Import-PrivateKey $privateBytes
    $raw = Get-PublicRaw $key
    $key.Dispose()
    $needsPublic = $true
    if (Test-Path $publicPath) {
        $needsPublic = -not (Same-Bytes ([IO.File]::ReadAllBytes($publicPath)) $raw)
    }
    if ($needsPublic) {
        [IO.File]::WriteAllBytes($publicPath, $raw)
        Write-Host "Publica regenerada desde la privada en $publicPath."
    } else {
        Write-Host 'La publica coincide con la privada: nada que hacer.'
    }
} else {
    $dir = Split-Path -Parent $privatePath
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $params = New-Object System.Security.Cryptography.CngKeyCreationParameters
    $params.ExportPolicy = [System.Security.Cryptography.CngExportPolicies]::AllowPlaintextExport
    $key = [System.Security.Cryptography.CngKey]::Create(
        [System.Security.Cryptography.CngAlgorithm]::ECDsaP256, $null, $params)
    $privateBytes = $key.Export(
        [System.Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)
    $raw = Get-PublicRaw $key
    $key.Dispose()
    [IO.File]::WriteAllBytes($privatePath, $privateBytes)
    [IO.File]::WriteAllBytes($publicPath, $raw)
    Write-Host 'Clave de firma creada.'
    Write-Host "Privada: $privatePath"
    Write-Host "Publica: $publicPath"
}

Write-Warning 'Guarda una copia de la clave privada en un lugar seguro, fuera de este equipo si es posible. Sin esa copia no se pueden firmar mas actualizaciones.'
