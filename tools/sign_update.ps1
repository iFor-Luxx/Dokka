# Firma DokkaSetup.exe para la actualizacion (ECDSA P-256 con SHA-256).
# Mensaje = bytes UTF-8 de "Dokka <version>\n" (LF) + bytes del instalador.
# Firma = r||s (64 bytes) en installer\salida\DokkaSetup.exe.sig.
# La version sale de [workspace.package] en Cargo.toml.
$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

function Fail($message) {
    Write-Error $message
    exit 1
}

$version = $null
$inPackage = $false
foreach ($line in (Get-Content (Join-Path $root 'Cargo.toml'))) {
    if ($line -match '^\s*\[workspace\.package\]') { $inPackage = $true; continue }
    if ($inPackage -and $line -match '^\s*\[') { break }
    if ($inPackage -and $line -match '^\s*version\s*=\s*"([^"]+)"') {
        $version = $Matches[1]
        break
    }
}
if ([string]::IsNullOrWhiteSpace($version)) {
    Fail 'No se pudo leer la version en [workspace.package] de Cargo.toml.'
}

$setupExe = Join-Path $root 'installer\salida\DokkaSetup.exe'
if (-not (Test-Path $setupExe)) {
    Fail "Falta el instalador en $setupExe."
}
$sigPath = "$setupExe.sig"

$privatePath = Join-Path $env:USERPROFILE '.dokka\firma\dokka-update.key'
if (-not (Test-Path $privatePath)) {
    Fail "No hay clave privada en $privatePath. Creala con tools\create_update_key.ps1."
}

$setupBytes = [IO.File]::ReadAllBytes($setupExe)
$prefix = [Text.Encoding]::UTF8.GetBytes("Dokka $version`n")
$message = New-Object byte[] ($prefix.Length + $setupBytes.Length)
[Array]::Copy($prefix, 0, $message, 0, $prefix.Length)
[Array]::Copy($setupBytes, 0, $message, $prefix.Length, $setupBytes.Length)

$privateBytes = [IO.File]::ReadAllBytes($privatePath)
try {
    $key = [System.Security.Cryptography.CngKey]::Import(
        $privateBytes,
        [System.Security.Cryptography.CngKeyBlobFormat]::EccPrivateBlob)
} catch {
    Fail "No se pudo importar la clave privada: $_"
}
$ecdsa = New-Object System.Security.Cryptography.ECDsaCng($key)
try {
    $signature = $ecdsa.SignData(
        $message,
        [System.Security.Cryptography.HashAlgorithmName]::SHA256)
} catch {
    Fail "No se pudo firmar: $_"
} finally {
    $ecdsa.Dispose()
    $key.Dispose()
}
if ($signature.Length -ne 64) {
    Fail "La firma no tiene 64 bytes (r||s): $($signature.Length)."
}
[IO.File]::WriteAllBytes($sigPath, $signature)
Write-Host "Firmado: $sigPath"
