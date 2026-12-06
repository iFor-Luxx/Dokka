//! Temporizador de un solo disparo para abrir paneles al pasar el cursor.
//!
//! Mientras el cursor sigue sobre un icono de la fila la isla arma la espera
//! de apertura; al salir del icono y del panel arma la de cierre para poder
//! cruzar el hueco. Sin panel ni candidato no hay sondeo: el hilo duerme.

use windows::Win32::UI::WindowsAndMessaging::{KillTimer, SetTimer};

use crate::{Surface, SurfaceEvent};

impl Surface {
    /// Arma el temporizador de hover o lo apaga con `None`.
    /// Un solo disparo: al cumplirse se avisa una vez y se apaga solo.
    pub fn set_menubar_hover_timer(&mut self, milliseconds: Option<u32>) {
        if let Some(timer) = self.hover_timer.take() {
            // SAFETY: cancela el temporizador creado abajo, del mismo hilo.
            let _ = unsafe { KillTimer(None, timer) };
        }
        let Some(milliseconds) = milliseconds else {
            return;
        };
        // SAFETY: temporizador del hilo, sin callback.
        let timer = unsafe { SetTimer(None, 0, milliseconds, None) };
        self.hover_timer = Some(timer);
    }

    /// Atiende el temporizador de hover, si es el suyo.
    pub(crate) fn hover_event(&mut self, id: usize) -> Option<SurfaceEvent> {
        if self.hover_timer != Some(id) {
            return None;
        }
        // SAFETY: cancela el temporizador creado arriba, de un solo disparo.
        let _ = unsafe { KillTimer(None, id) };
        self.hover_timer = None;
        Some(SurfaceEvent::MenubarHoverElapsed)
    }
}
