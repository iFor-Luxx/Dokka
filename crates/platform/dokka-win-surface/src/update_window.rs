use windows::Win32::Foundation::{HWND, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows::Win32::UI::WindowsAndMessaging::{
    HTCAPTION, HWND_NOTOPMOST, HWND_TOPMOST, SW_HIDE, SW_MINIMIZE, SW_SHOWNORMAL, SWP_NOMOVE,
    SWP_NOSIZE, SWP_SHOWWINDOW, SendMessageW, SetWindowPos, ShowWindow, WM_NCLBUTTONDOWN,
};

use crate::anchor_window::resize_keeping_top;
use crate::foreground::foreground_window;
use crate::place_window::place_outer_centered;
use crate::{Surface, SurfaceHandle};

impl Surface {
    pub fn update_handle(&self) -> SurfaceHandle {
        SurfaceHandle::new(self.update)
    }

    /// Centra el contenido una vez con el aire de la sombra alrededor.
    pub fn update_place(
        &mut self,
        content_width: f32,
        content_height: f32,
        margin: f32,
    ) -> Result<(), crate::SurfaceError> {
        if self.update_placed {
            return Ok(());
        }
        self.update_scale =
            place_outer_centered(self.update, content_width, content_height, margin)?;
        self.update_placed = true;
        Ok(())
    }

    /// Cambia el alto del contenido dejando fijo el borde superior. Devuelve
    /// cuánto subió la ventana (en lógicas) si no cabía por abajo.
    pub fn update_resize_height(
        &mut self,
        content_height: f32,
        margin: f32,
    ) -> Result<f32, crate::SurfaceError> {
        let shift = resize_keeping_top(self.update, content_height, margin)?;
        Ok(shift)
    }

    /// Minimiza la ventana con el semáforo amarillo.
    pub fn update_minimize(&mut self) {
        // SAFETY: la ventana es propia.
        unsafe {
            let _ = ShowWindow(self.update, SW_MINIMIZE);
        }
    }

    /// Muestra la ventana; si ya estaba visible, la trae al frente.
    pub fn update_show(&mut self) -> Result<(), crate::SurfaceError> {
        // SAFETY: la ventana es propia y sigue viva mientras sea visible u oculta.
        unsafe {
            let _ = ShowWindow(self.update, SW_SHOWNORMAL);
            let _ = SetWindowPos(
                self.update,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
            let _ = SetWindowPos(
                self.update,
                Some(HWND_NOTOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_SHOWWINDOW,
            );
        }
        foreground_window(self.update);
        self.update_visible = true;
        Ok(())
    }

    /// Oculta la ventana sin destruirla: Dokka sigue en marcha.
    pub fn update_hide(&mut self) {
        if !self.update_visible {
            return;
        }
        // SAFETY: la ventana es propia.
        unsafe {
            let _ = ShowWindow(self.update, SW_HIDE);
        }
        self.update_visible = false;
    }

    /// Empieza el arrastre nativo desde la franja superior.
    pub fn update_begin_drag(&self) {
        // SAFETY: la ventana es propia; el mensaje entra en su bucle modal y
        // vuelve al soltar el botón.
        unsafe {
            let _ = ReleaseCapture();
            let _ = SendMessageW(
                self.update,
                WM_NCLBUTTONDOWN,
                Some(WPARAM(HTCAPTION as usize)),
                None,
            );
        }
    }

    /// Escala de la ventana de actualización para pasar a píxeles.
    pub fn update_scale(&self) -> f32 {
        self.update_scale.max(1.0)
    }

    /// `true` mientras la actualización está visible.
    pub fn is_update_visible(&self) -> bool {
        self.update_visible
    }

    /// `true` si una app a pantalla completa tapa la barra.
    pub fn is_fullscreen(&self) -> bool {
        self.menubar_fullscreen
    }

    pub(crate) fn update_window(&self) -> HWND {
        self.update
    }
}
