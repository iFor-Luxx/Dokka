//! La pantalla real del usuario: retirar sus ventanas y fotografiar lo que queda.
//!
//! La foto es el fondo del recorrido: se guarda solo en este equipo y se borra
//! al cerrarlo.
use std::path::Path;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, CAPTUREBLT, CreateCompatibleBitmap,
    CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, HBITMAP, HDC,
    ReleaseDC, SRCCOPY, SelectObject,
};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowW, GetSystemMetrics, PostMessageW, SM_CXSCREEN, SM_CYSCREEN, WM_COMMAND,
};
use windows::core::w;

/// Orden de la barra de tareas para minimizar todo, con su animación.
const MINIMIZE_ALL: usize = 419;
const FILE_HEADER: u32 = 14;
const INFO_HEADER: u32 = 40;

/// Pide a Windows que retire todas las ventanas abiertas.
pub(crate) fn minimize_open_windows() {
    // SAFETY: nombre estático; el mensaje no lleva punteros.
    unsafe {
        if let Ok(tray) = FindWindowW(w!("Shell_TrayWnd"), None) {
            let _ = PostMessageW(Some(tray), WM_COMMAND, WPARAM(MINIMIZE_ALL), LPARAM(0));
        }
    }
}

/// Guarda en `path` un BMP del monitor principal.
pub(crate) fn capture_screen(path: &Path) -> Result<(), String> {
    // SAFETY: solo lee las medidas del monitor principal.
    let (width, height) = unsafe { (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)) };
    if width <= 0 || height <= 0 {
        return Err("no se pudo medir la pantalla".to_owned());
    }
    // SAFETY: el contexto de pantalla se suelta más abajo.
    let screen = unsafe { GetDC(None) };
    // SAFETY: `screen` sigue válido; ambos objetos se destruyen más abajo.
    let (memory, bitmap) = unsafe {
        (
            CreateCompatibleDC(Some(screen)),
            CreateCompatibleBitmap(screen, width, height),
        )
    };
    let pixels = copy_pixels(screen, memory, bitmap, width, height);
    // SAFETY: objetos creados arriba y ya sin seleccionar.
    unsafe {
        let _ = DeleteObject(bitmap.into());
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
    }
    let pixels = pixels.ok_or_else(|| "no se pudo copiar la pantalla".to_owned())?;
    std::fs::write(path, bmp(width, height, &pixels)).map_err(|error| error.to_string())
}

/// Copia la pantalla al mapa y devuelve sus píxeles de abajo arriba.
fn copy_pixels(
    screen: HDC,
    memory: HDC,
    bitmap: HBITMAP,
    width: i32,
    height: i32,
) -> Option<Vec<u8>> {
    let mut pixels = vec![0_u8; width as usize * height as usize * 4];
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: INFO_HEADER,
            biWidth: width,
            biHeight: height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: los contextos y el mapa son válidos y `pixels` tiene el tamaño
    // exacto de `height` filas de 32 bits.
    unsafe {
        let previous = SelectObject(memory, bitmap.into());
        let copied = BitBlt(
            memory,
            0,
            0,
            width,
            height,
            Some(screen),
            0,
            0,
            SRCCOPY | CAPTUREBLT,
        );
        // `GetDIBits` exige que el mapa no esté seleccionado.
        SelectObject(memory, previous);
        copied.ok()?;
        let rows = GetDIBits(
            memory,
            bitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        (rows == height).then_some(pixels)
    }
}

/// Envuelve los píxeles en las dos cabeceras de un archivo BMP.
fn bmp(width: i32, height: i32, pixels: &[u8]) -> Vec<u8> {
    let offset = FILE_HEADER + INFO_HEADER;
    let mut file = Vec::with_capacity(offset as usize + pixels.len());
    file.extend_from_slice(b"BM");
    file.extend_from_slice(&(offset + pixels.len() as u32).to_le_bytes());
    file.extend_from_slice(&0_u32.to_le_bytes());
    file.extend_from_slice(&offset.to_le_bytes());
    file.extend_from_slice(&INFO_HEADER.to_le_bytes());
    file.extend_from_slice(&width.to_le_bytes());
    file.extend_from_slice(&height.to_le_bytes());
    file.extend_from_slice(&1_u16.to_le_bytes());
    file.extend_from_slice(&32_u16.to_le_bytes());
    // Sin compresión y el resto de la cabecera a cero.
    file.extend_from_slice(&[0; 24]);
    file.extend_from_slice(pixels);
    file
}
