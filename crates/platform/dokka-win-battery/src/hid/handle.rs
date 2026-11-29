//! Apertura y lectura de colecciones HID con límite de tiempo.
//!
//! Toda espera usa E/S solapada: si el aparato no contesta, se cancela
//! la operación y se devuelve `None` en vez de bloquear el hilo.

use windows::Win32::Devices::HumanInterfaceDevice::{
    HidD_GetFeature, HidD_GetInputReport, HidD_SetFeature,
};
use windows::Win32::Foundation::{
    CloseHandle, ERROR_IO_PENDING, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_OBJECT_0,
};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_FLAG_OVERLAPPED, FILE_FLAGS_AND_ATTRIBUTES,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING, ReadFile, WriteFile,
};
use windows::Win32::System::IO::{CancelIo, GetOverlappedResult, OVERLAPPED};
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::{HRESULT, HSTRING, PCWSTR};

/// Espera máxima de una lectura o escritura; el receptor contesta en ms.
pub(crate) const READ_TIMEOUT_MS: u32 = 1000;
/// Espera entre vaciados de informes viejos.
const DRAIN_MS: u32 = 50;

/// Colección HID abierta; se cierra sola al salir.
pub(crate) struct Handle(HANDLE);

impl Handle {
    /// Abre para leer y escribir (preguntas y respuestas).
    pub(crate) fn open_io(path: &str) -> Option<Self> {
        open(path, GENERIC_READ.0 | GENERIC_WRITE.0, FILE_FLAG_OVERLAPPED)
    }

    /// Abre solo para consultar (descripción y capacidades).
    pub(crate) fn open_query(path: &str) -> Option<Self> {
        open(path, 0, FILE_ATTRIBUTE_NORMAL)
    }

    pub(crate) fn raw(&self) -> HANDLE {
        self.0
    }

    /// Envía un informe de salida; `false` si no se pudo.
    pub(crate) fn write_output(&self, report: &[u8], timeout_ms: u32) -> bool {
        let event = match Event::new() {
            Some(event) => event,
            None => return false,
        };
        let mut overlapped = OVERLAPPED {
            hEvent: event.get(),
            ..Default::default()
        };
        let mut written = 0u32;
        // SAFETY: `overlapped` vive hasta el final y `event` avisa del fin.
        let started = unsafe {
            WriteFile(
                self.0,
                Some(report),
                Some(&mut written),
                Some(&mut overlapped),
            )
        };
        match started {
            Ok(()) => true,
            Err(error) if error.code() == HRESULT::from_win32(ERROR_IO_PENDING.0) => {
                overlapped_wait(self.0, &mut overlapped, event.get(), timeout_ms).is_some()
            }
            Err(_) => false,
        }
    }

    /// Envía un informe de feature (una orden de lectura).
    pub(crate) fn set_feature(&self, report: &[u8]) -> bool {
        // SAFETY: `report` es válido durante la llamada.
        unsafe { HidD_SetFeature(self.0, report.as_ptr().cast(), report_len(report)) }
    }

    /// Pide el informe de feature actual (solo lectura).
    pub(crate) fn get_feature(&self, report: &mut [u8]) -> bool {
        // SAFETY: `report` es válido y lo rellena el controlador.
        unsafe { HidD_GetFeature(self.0, report.as_mut_ptr().cast(), report_len(report)) }
    }

    /// Pide el informe de entrada actual (solo lectura).
    pub(crate) fn input_report(&self, report: &mut [u8]) -> bool {
        // SAFETY: `report` es válido y lo rellena el controlador.
        unsafe { HidD_GetInputReport(self.0, report.as_mut_ptr().cast(), report_len(report)) }
    }

    /// Lee un informe de entrada con límite de tiempo.
    pub(crate) fn read_input(&self, buf: &mut [u8], timeout_ms: u32) -> Option<usize> {
        let event = Event::new()?;
        let mut overlapped = OVERLAPPED {
            hEvent: event.get(),
            ..Default::default()
        };
        let mut done = 0u32;
        // SAFETY: `overlapped` y `event` viven hasta el final de la espera.
        let started =
            unsafe { ReadFile(self.0, Some(buf), Some(&mut done), Some(&mut overlapped)) };
        match started {
            Ok(()) => Some(done as usize),
            Err(error) if error.code() == HRESULT::from_win32(ERROR_IO_PENDING.0) => {
                overlapped_wait(self.0, &mut overlapped, event.get(), timeout_ms)
                    .map(|got| got as usize)
            }
            Err(_) => None,
        }
    }

    /// Descarta informes viejos encolados, sin bloquear.
    pub(crate) fn drain(&self, capacity: usize) {
        let mut trash = vec![0u8; capacity.clamp(1, 256)];
        for _ in 0..8 {
            if self.read_input(&mut trash, DRAIN_MS).is_none() {
                break;
            }
        }
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: el handle es nuestro y ya no se usa.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

fn open(path: &str, access: u32, flags: FILE_FLAGS_AND_ATTRIBUTES) -> Option<Handle> {
    let name: HSTRING = path.into();
    // SAFETY: solo se abre el aparato indicado; sin crear ni truncar nada.
    let handle = unsafe {
        CreateFileW(
            &name,
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            flags,
            None,
        )
    };
    match handle {
        Ok(handle) if !handle.is_invalid() => Some(Handle(handle)),
        _ => None,
    }
}

/// Espera acotada a una E/S solapada; al vencer cancela y devuelve `None`.
fn overlapped_wait(
    handle: HANDLE,
    overlapped: &mut OVERLAPPED,
    event: HANDLE,
    timeout_ms: u32,
) -> Option<u32> {
    // SAFETY: `event` es nuestro y `overlapped` sigue vivo.
    let done = unsafe { WaitForSingleObject(event, timeout_ms) };
    if done == WAIT_OBJECT_0 {
        let mut bytes = 0u32;
        // SAFETY: la operación ya terminó; solo se lee el resultado.
        let ok = unsafe { GetOverlappedResult(handle, overlapped, &mut bytes, false) };
        return ok.ok().map(|()| bytes);
    }
    // SAFETY: se cancela la E/S de este hilo antes de soltar `overlapped`.
    let _ = unsafe { CancelIo(handle) };
    let mut bytes = 0u32;
    // SAFETY: hay que esperar a que Windows suelte `overlapped` y el búfer
    // antes de liberarlos; tras cancelar, la operación termina enseguida.
    let _ = unsafe { GetOverlappedResult(handle, overlapped, &mut bytes, true) };
    None
}

fn report_len(report: &[u8]) -> u32 {
    let len = report.len();
    if len > u32::MAX as usize {
        u32::MAX
    } else {
        len as u32
    }
}

/// Evento manual para una E/S solapada; se cierra solo al salir.
struct Event(HANDLE);

impl Event {
    fn new() -> Option<Self> {
        // SAFETY: evento anónimo de este proceso; se cierra con Drop.
        let handle = unsafe { CreateEventW(None, true, false, PCWSTR::null()) };
        match handle {
            Ok(handle) if !handle.is_invalid() => Some(Self(handle)),
            _ => None,
        }
    }

    fn get(&self) -> HANDLE {
        self.0
    }
}

impl Drop for Event {
    fn drop(&mut self) {
        // SAFETY: el evento es nuestro y ya no se usa.
        let _ = unsafe { CloseHandle(self.0) };
    }
}
