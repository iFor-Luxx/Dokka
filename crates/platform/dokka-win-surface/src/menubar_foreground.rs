use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetWindowThreadProcessId,
};

use crate::Surface;

/// Capacidad del búfer para el nombre de clase de la ventana al frente.
const CLASS_NAME_CAPACITY: usize = 64;

impl Surface {
    /// `true` si la ventana al frente es de otra app: existe, no es ninguna
    /// ventana de este proceso y no es el escritorio. Sin ventana al frente,
    /// `false`. Solo lee el estado de Windows; no toca la barra.
    pub fn menubar_lost_foreground(&self) -> bool {
        if self.menubar.is_invalid() {
            return false;
        }
        // SAFETY: consultas de solo lectura; el búfer vive durante la llamada.
        unsafe {
            let foreground = GetForegroundWindow();
            if foreground.is_invalid() || foreground == self.menubar {
                return false;
            }
            let mut owner = 0;
            GetWindowThreadProcessId(foreground, Some(&mut owner));
            if owner == GetCurrentProcessId() {
                return false;
            }
            let mut name = [0_u16; CLASS_NAME_CAPACITY];
            let length = GetClassNameW(foreground, &mut name).max(0) as usize;
            let class = String::from_utf16_lossy(&name[..length]);
            if class == "Progman" || class == "WorkerW" {
                return false;
            }
            true
        }
    }
}
