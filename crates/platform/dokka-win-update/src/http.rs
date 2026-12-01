//! Descargas por WinHTTP.
//!
//! Solo HTTPS. Las redirecciones se siguen a mano para no bajar nunca a `http`.
#![allow(unsafe_code)]

use std::ffi::c_void;

use dokka_model::UpdateFailure;
use windows::Win32::Networking::WinHttp::{
    WINHTTP_ACCESS_TYPE_DEFAULT_PROXY, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE,
    WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_LOCATION,
    WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
    WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
};
use windows::core::{HSTRING, PCWSTR, w};

/// Tiempos de espera en milisegundos: resolver, conectar, enviar y recibir.
const TIMEOUT_RESOLVE_MS: i32 = 15_000;
const TIMEOUT_CONNECT_MS: i32 = 15_000;
const TIMEOUT_SEND_MS: i32 = 30_000;
const TIMEOUT_RECEIVE_MS: i32 = 30_000;
/// Redirecciones seguidas como máximo antes de rendirse.
const MAX_REDIRECTS: u8 = 5;
/// Cuánto se lee de cada vez.
const CHUNK_BYTES: usize = 16 * 1024;
/// Cuánto cabe en la cabecera `Location` de una redirección.
const LOCATION_CHARS: usize = 4096;

/// Descarga `url` por trozos. `on_chunk` recibe cada trozo y con `false`
/// cancela, y entonces vuelve `Ok(false)`. Solo acepta `https`.
pub(crate) fn get(
    url: &str,
    on_chunk: &mut dyn FnMut(&[u8]) -> bool,
) -> Result<bool, UpdateFailure> {
    run_request(url, on_chunk)
}

/// Descarga `url` entera. Falla si supera `max` bytes. Solo acepta `https`.
pub(crate) fn get_bytes(url: &str, max: usize) -> Result<Vec<u8>, UpdateFailure> {
    let mut body = Vec::new();
    let done = run_request(
        url,
        &mut |chunk: &[u8]| {
            if body.len().saturating_add(chunk.len()) > max {
                return false;
            }
            body.extend_from_slice(chunk);
            true
        },
    )?;
    if done {
        Ok(body)
    } else {
        Err(UpdateFailure::Other(
            "la respuesta supera el tamaño máximo".to_owned(),
        ))
    }
}

/// Mango de WinHTTP que se cierra solo al salir.
struct Handle(*mut c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: el mango lo dio WinHTTP y aún no se cerró; `drop` corre una sola vez.
            let _ = unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// Lo que sale de un intento: terminar o seguir a otra dirección.
enum Outcome {
    Finished(bool),
    Redirect(String),
}

/// Anfitrión, puerto y ruta ya separados de una URL `https`.
struct UrlParts {
    host: String,
    port: u16,
    target: String,
}

/// Pide `url` siguiendo redirecciones `https`. Vuelve `false` si se canceló.
fn run_request(
    url: &str,
    on_chunk: &mut dyn FnMut(&[u8]) -> bool,
) -> Result<bool, UpdateFailure> {
    // SAFETY: abrir la sesión solo lee el agente y el proxy del sistema.
    let session = Handle(unsafe {
        WinHttpOpen(
            w!("Dokka"),
            WINHTTP_ACCESS_TYPE_DEFAULT_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    });
    if session.0.is_null() {
        return Err(UpdateFailure::Network);
    }
    // SAFETY: el mango es de sesión y los tiempos van en milisegundos.
    unsafe {
        WinHttpSetTimeouts(
            session.0,
            TIMEOUT_RESOLVE_MS,
            TIMEOUT_CONNECT_MS,
            TIMEOUT_SEND_MS,
            TIMEOUT_RECEIVE_MS,
        )
    }
    .map_err(|_| UpdateFailure::Network)?;
    let mut current = url.to_owned();
    for _ in 0..=MAX_REDIRECTS {
        match single_attempt(&session, &current, on_chunk)? {
            Outcome::Finished(done) => return Ok(done),
            Outcome::Redirect(next) => current = next,
        }
    }
    Err(UpdateFailure::Network)
}

/// Un intento sin redirección automática: cada destino se revisa a mano.
fn single_attempt(
    session: &Handle,
    url: &str,
    on_chunk: &mut dyn FnMut(&[u8]) -> bool,
) -> Result<Outcome, UpdateFailure> {
    let parts = split_url(url).ok_or(UpdateFailure::Network)?;
    let host = HSTRING::from(parts.host.as_str());
    // SAFETY: `host` vive durante la llamada.
    let connection = Handle(unsafe { WinHttpConnect(session.0, &host, parts.port, 0) });
    if connection.0.is_null() {
        return Err(UpdateFailure::Network);
    }
    let target = HSTRING::from(parts.target.as_str());
    // SAFETY: `target` vive durante la llamada; sin tipos acepta cualquiera.
    let request = Handle(unsafe {
        WinHttpOpenRequest(
            connection.0,
            w!("GET"),
            &target,
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    });
    if request.0.is_null() {
        return Err(UpdateFailure::Network);
    }
    // Sin redirecciones automáticas: cada destino se comprueba antes de seguirlo.
    let no_redirect = WINHTTP_DISABLE_REDIRECTS.to_le_bytes();
    // SAFETY: mango de petición válido y el búfer trae un `DWORD`.
    unsafe {
        WinHttpSetOption(
            Some(request.0 as *const c_void),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(no_redirect.as_slice()),
        )
    }
    .map_err(|_| UpdateFailure::Network)?;
    // SAFETY: la petición es válida y se envía sin cuerpo.
    unsafe { WinHttpSendRequest(request.0, None, None, 0, 0, 0) }
        .map_err(|_| UpdateFailure::Network)?;
    // SAFETY: la petición ya se envió y se espera su respuesta.
    unsafe { WinHttpReceiveResponse(request.0, std::ptr::null_mut()) }
        .map_err(|_| UpdateFailure::Network)?;
    match status_code(&request)? {
        200 => Ok(Outcome::Finished(read_body(&request, on_chunk)?)),
        301 | 302 | 303 | 307 | 308 => {
            let next = redirect_target(&request)?;
            if next.starts_with("https://") {
                Ok(Outcome::Redirect(next))
            } else {
                // Nunca se baja a `http` ni a nada raro.
                Err(UpdateFailure::Network)
            }
        }
        _ => Err(UpdateFailure::Network),
    }
}

/// Separa una URL `https://...` en anfitrión, puerto y ruta. Lo demás se rechaza.
fn split_url(url: &str) -> Option<UrlParts> {
    let rest = url.strip_prefix("https://")?;
    let end = rest
        .find(|cell| cell == '/' || cell == '?' || cell == '#')
        .unwrap_or(rest.len());
    let (authority, mut target) = rest.split_at(end);
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    if let Some(hash) = target.find('#') {
        target = &target[..hash];
    }
    let target = if target.is_empty() { "/" } else { target };
    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        // Literal IPv6 entre corchetes, con puerto opcional.
        let end = bracketed.find(']')?;
        let after = &bracketed[end + 1..];
        let port = match after.strip_prefix(':') {
            Some(text) => text.parse::<u16>().ok()?,
            None => {
                if after.is_empty() {
                    443
                } else {
                    return None;
                }
            }
        };
        (&bracketed[..end], port)
    } else {
        match authority.rfind(':') {
            Some(index) => {
                let port = authority[index + 1..].parse::<u16>().ok()?;
                (&authority[..index], port)
            }
            None => (authority, 443),
        }
    };
    if host.is_empty() {
        return None;
    }
    Some(UrlParts {
        host: host.to_owned(),
        port,
        target: target.to_owned(),
    })
}

/// Código de estado de la respuesta (`200`, `302`...).
fn status_code(request: &Handle) -> Result<u32, UpdateFailure> {
    let mut code: u32 = 0;
    let mut length: u32 = std::mem::size_of::<u32>() as u32;
    // SAFETY: `code` admite un `DWORD` y no se pide ninguna cabecera por nombre.
    unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&mut code as *mut u32).cast()),
            &mut length,
            std::ptr::null_mut(),
        )
    }
    .map_err(|_| UpdateFailure::Network)?;
    Ok(code)
}

/// Destino de la cabecera `Location` en una redirección.
fn redirect_target(request: &Handle) -> Result<String, UpdateFailure> {
    let mut wide = vec![0_u16; LOCATION_CHARS];
    let mut length: u32 = (LOCATION_CHARS * 2) as u32;
    // SAFETY: el búfer admite `length` bytes y no se pide ninguna cabecera por nombre.
    unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_LOCATION,
            PCWSTR::null(),
            Some(wide.as_mut_ptr().cast()),
            &mut length,
            std::ptr::null_mut(),
        )
    }
    .map_err(|_| UpdateFailure::Network)?;
    let end = wide
        .iter()
        .position(|cell| *cell == 0)
        .unwrap_or(wide.len());
    Ok(String::from_utf16_lossy(&wide[..end]))
}

/// Lee el cuerpo por trozos hasta agotar la respuesta.
fn read_body(
    request: &Handle,
    on_chunk: &mut dyn FnMut(&[u8]) -> bool,
) -> Result<bool, UpdateFailure> {
    let mut chunk = vec![0_u8; CHUNK_BYTES];
    loop {
        let mut read: u32 = 0;
        // SAFETY: `chunk` admite los bytes pedidos y `read` recibe lo leído.
        unsafe {
            WinHttpReadData(
                request.0,
                chunk.as_mut_ptr().cast(),
                CHUNK_BYTES as u32,
                &mut read,
            )
        }
        .map_err(|_| UpdateFailure::Network)?;
        let read = read as usize;
        if read == 0 {
            return Ok(true);
        }
        if !on_chunk(&chunk[..read]) {
            return Ok(false);
        }
    }
}

