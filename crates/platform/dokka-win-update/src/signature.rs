#![allow(unsafe_code)]
//! Comprobación de la firma del instalador con la clave pública de Dokka.
//!
//! El mensaje firmado es `Dokka <versión>\n` seguido de los bytes del
//! instalador; así la firma ata la versión y no vale una firma vieja.

use std::ptr;

use dokka_model::Version;
use windows::Win32::Foundation::STATUS_SUCCESS;
use windows::Win32::Security::Cryptography::{
    BCRYPT_ALG_HANDLE, BCRYPT_ECCPUBLIC_BLOB, BCRYPT_ECDSA_P256_ALGORITHM,
    BCRYPT_ECDSA_PUBLIC_P256_MAGIC, BCRYPT_FLAGS, BCRYPT_HANDLE, BCRYPT_HASH_HANDLE,
    BCRYPT_KEY_HANDLE, BCRYPT_OBJECT_LENGTH, BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS,
    BCRYPT_SHA256_ALGORITHM, BCryptCloseAlgorithmProvider, BCryptCreateHash, BCryptDestroyHash,
    BCryptDestroyKey, BCryptFinishHash, BCryptGetProperty, BCryptHashData, BCryptImportKeyPair,
    BCryptOpenAlgorithmProvider, BCryptVerifySignature,
};
use windows::core::PCWSTR;

/// Clave pública ECDSA P-256 (`X || Y`, 64 bytes) que firma los instaladores.
const PUBLIC_KEY: &[u8; 64] = include_bytes!("public_key.bin");
/// Longitud de cada coordenada (`X`, `Y`) y de cada mitad (`r`, `s`).
const COORD_LEN: usize = 32;
/// La firma son 64 bytes crudos `r || s`.
pub(crate) const SIGNATURE_LEN: usize = 64;
/// SHA-256 produce 32 bytes.
const DIGEST_LEN: usize = 32;
/// Tamaño máximo del objeto de hash que se acepta de CNG.
const MAX_HASH_OBJECT_LEN: usize = 4096;

/// Comprueba que `signature` sea la firma del instalador para esta versión.
///
/// Devuelve `false` si la firma no tiene 64 bytes, si aún no hay clave
/// (todo ceros) o si CNG la rechaza. Ningún problema es error: todo lo no
/// válido es "firma no válida".
pub(crate) fn verify_installer(version: &Version, installer: &[u8], signature: &[u8]) -> bool {
    if signature.len() != SIGNATURE_LEN {
        return false;
    }
    if PUBLIC_KEY.iter().all(|byte| *byte == 0) {
        return false;
    }
    let prefix = format!("Dokka {version}\n");
    let digest = match sha256_two(prefix.as_bytes(), installer) {
        Some(digest) => digest,
        None => return false,
    };
    verify_digest(&digest, signature)
}

/// SHA-256 de `first` seguido de `second`, sin juntarlos en memoria.
fn sha256_two(first: &[u8], second: &[u8]) -> Option<[u8; DIGEST_LEN]> {
    let provider = Provider::open(BCRYPT_SHA256_ALGORITHM)?;
    let mut hash = OngoingHash::start(&provider, first)?;
    if !hash.push(second) {
        return None;
    }
    hash.finish()
}

/// Comprueba la firma sobre un resumen ya calculado.
fn verify_digest(digest: &[u8], signature: &[u8]) -> bool {
    let key = match PublicKey::load() {
        Some(key) => key,
        None => return false,
    };
    // SAFETY: la clave es válida y el resumen y la firma viven durante la llamada.
    let status =
        unsafe { BCryptVerifySignature(key.handle, None, digest, signature, BCRYPT_FLAGS(0)) };
    status == STATUS_SUCCESS
}

/// Proveedor CNG abierto; se cierra solo al salir.
struct Provider {
    handle: BCRYPT_ALG_HANDLE,
}

impl Provider {
    /// Abre un proveedor por su nombre (`BCRYPT_*_ALGORITHM`).
    fn open(algorithm: PCWSTR) -> Option<Self> {
        let mut handle = BCRYPT_ALG_HANDLE(ptr::null_mut());
        // SAFETY: `handle` es escribible y CNG lo rellena antes de volver.
        let status = unsafe {
            BCryptOpenAlgorithmProvider(
                &mut handle,
                algorithm,
                PCWSTR::null(),
                BCRYPT_OPEN_ALGORITHM_PROVIDER_FLAGS(0),
            )
        };
        if status == STATUS_SUCCESS && !handle.is_invalid() {
            Some(Self { handle })
        } else {
            None
        }
    }
}

impl Drop for Provider {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: el proveedor es nuestro y ya no se usa.
            unsafe {
                let _ = BCryptCloseAlgorithmProvider(self.handle, 0);
            }
        }
    }
}

/// Resumen SHA-256 en curso; se destruye solo al salir.
struct OngoingHash {
    handle: BCRYPT_HASH_HANDLE,
    _object: Vec<u8>, // Ha de vivir mientras viva el resumen.
}

impl OngoingHash {
    /// Empieza un resumen y mete ya el primer tramo.
    fn start(provider: &Provider, first: &[u8]) -> Option<Self> {
        let mut hash = Self {
            handle: BCRYPT_HASH_HANDLE(ptr::null_mut()),
            _object: vec![0; object_length(provider)?],
        };
        // SAFETY: el objeto tiene el tamaño que pidió CNG y vive en `hash`.
        let status = unsafe {
            BCryptCreateHash(
                provider.handle,
                &mut hash.handle,
                Some(&mut hash._object[..]),
                None,
                0,
            )
        };
        if status != STATUS_SUCCESS || hash.handle.is_invalid() {
            return None;
        }
        if hash.push(first) { Some(hash) } else { None }
    }

    /// Añade otro tramo al resumen.
    fn push(&mut self, more: &[u8]) -> bool {
        if more.is_empty() {
            return true;
        }
        // SAFETY: el resumen es válido y `more` vive durante la llamada.
        unsafe { BCryptHashData(self.handle, more, 0) == STATUS_SUCCESS }
    }

    /// Termina el resumen y devuelve sus 32 bytes.
    fn finish(&mut self) -> Option<[u8; DIGEST_LEN]> {
        let mut digest = [0u8; DIGEST_LEN];
        // SAFETY: el resumen es válido y `digest` lo rellena CNG.
        if unsafe { BCryptFinishHash(self.handle, &mut digest, 0) } == STATUS_SUCCESS {
            Some(digest)
        } else {
            None
        }
    }
}

impl Drop for OngoingHash {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: el resumen es nuestro y ya no se usa.
            unsafe {
                let _ = BCryptDestroyHash(self.handle);
            }
        }
    }
}

/// Tamaño del objeto de hash que pide el proveedor SHA-256.
fn object_length(provider: &Provider) -> Option<usize> {
    let mut raw = [0u8; 4];
    let mut done = 0u32;
    // SAFETY: `raw` recibe el ULONG que devuelve CNG.
    let status = unsafe {
        BCryptGetProperty(
            BCRYPT_HANDLE(provider.handle.0),
            BCRYPT_OBJECT_LENGTH,
            Some(&mut raw[..]),
            &mut done,
            0,
        )
    };
    if status != STATUS_SUCCESS {
        return None;
    }
    let len = u32::from_le_bytes(raw) as usize;
    (len > 0 && len <= MAX_HASH_OBJECT_LEN).then_some(len)
}

/// Clave pública importada; se destruye sola al salir.
struct PublicKey {
    handle: BCRYPT_KEY_HANDLE,
}

impl PublicKey {
    /// Importa `PUBLIC_KEY` como `ECCPUBLICBLOB` de P-256.
    fn load() -> Option<Self> {
        let provider = Provider::open(BCRYPT_ECDSA_P256_ALGORITHM)?;
        let mut blob = [0u8; 8 + COORD_LEN * 2];
        blob[0..4].copy_from_slice(&BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
        blob[4..8].copy_from_slice(&(COORD_LEN as u32).to_le_bytes());
        blob[8..8 + COORD_LEN].copy_from_slice(&PUBLIC_KEY[..COORD_LEN]);
        blob[8 + COORD_LEN..].copy_from_slice(&PUBLIC_KEY[COORD_LEN..]);
        let mut handle = BCRYPT_KEY_HANDLE(ptr::null_mut());
        // SAFETY: el blob sigue el formato `ECCPUBLICBLOB` y vive durante la llamada.
        let status = unsafe {
            BCryptImportKeyPair(
                provider.handle,
                None,
                BCRYPT_ECCPUBLIC_BLOB,
                &mut handle,
                &blob,
                0,
            )
        };
        if status == STATUS_SUCCESS && !handle.is_invalid() {
            Some(Self { handle })
        } else {
            None
        }
    }
}

impl Drop for PublicKey {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: la clave es nuestra y ya no se usa.
            unsafe {
                let _ = BCryptDestroyKey(self.handle);
            }
        }
    }
}
