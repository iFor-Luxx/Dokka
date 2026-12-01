//! Estado de la ventana: versión instalada, estado, hover y desplazamiento.

use dokka_model::{UpdateStatus, Version};
use dokka_theme::{Theme, updates as measures};

use super::texts::notes_height;

/// Control bajo el punto: semáforo rojo o botones del pie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateControl {
    TrafficClose,
    Primary,
    Secondary,
}

/// Fracción comparable para la huella de repintado, sin `NaN`.
#[derive(Debug, Clone, Copy)]
pub struct PaintedF32(pub f32);

impl PartialEq for PaintedF32 {
    fn eq(&self, other: &Self) -> bool {
        self.0.to_bits() == other.0.to_bits()
    }
}

/// Lo ya dibujado, para que el shell solo repinte si cambió algo.
#[derive(Debug, Clone, PartialEq)]
pub struct PaintedUpdate {
    pub status: UpdateStatus,
    pub current: Version,
    pub hovered: Option<UpdateControl>,
    pub pressed: Option<UpdateControl>,
    pub scroll: PaintedF32,
}

/// Ventana blanca de actualización.
#[derive(Debug)]
pub struct UpdateWindow {
    theme: Theme,
    current: Version,
    status: UpdateStatus,
    hovered: Option<UpdateControl>,
    pressed: Option<UpdateControl>,
    scroll: f32,
}

impl UpdateWindow {
    /// `current` es la versión instalada hoy.
    pub fn new(theme: Theme, current: Version) -> Self {
        Self {
            theme,
            current,
            status: UpdateStatus::Idle,
            hovered: None,
            pressed: None,
            scroll: 0.0,
        }
    }

    /// Guarda el estado nuevo y vuelve arriba de las novedades.
    pub fn set_status(&mut self, status: &UpdateStatus) {
        self.status = status.clone();
        self.scroll = 0.0;
        self.hovered = None;
        self.pressed = None;
    }

    /// Baja o sube las novedades; se queda dentro de lo que hay.
    pub fn scroll(&mut self, delta: f32) {
        self.scroll = (self.scroll + delta).clamp(0.0, self.scroll_max());
    }

    /// Lo ya dibujado, para repintar solo si cambió.
    pub fn painted(&self) -> PaintedUpdate {
        PaintedUpdate {
            status: self.status.clone(),
            current: self.current,
            hovered: self.hovered,
            pressed: self.pressed,
            scroll: PaintedF32(self.scroll),
        }
    }

    pub(crate) fn theme(&self) -> &Theme {
        &self.theme
    }

    pub(crate) fn status(&self) -> &UpdateStatus {
        &self.status
    }

    pub(crate) fn current(&self) -> Version {
        self.current
    }

    pub(crate) fn hovered(&self) -> Option<UpdateControl> {
        self.hovered
    }

    pub(crate) fn pressed(&self) -> Option<UpdateControl> {
        self.pressed
    }

    pub(crate) fn scroll_offset(&self) -> f32 {
        self.scroll
    }

    pub(crate) fn set_hovered(&mut self, hovered: Option<UpdateControl>) {
        self.hovered = hovered;
    }

    pub(crate) fn set_pressed(&mut self, pressed: Option<UpdateControl>) {
        self.pressed = pressed;
    }

    /// Cuánto puede bajar la rueda con las novedades de hoy.
    fn scroll_max(&self) -> f32 {
        let release = self.status.release();
        let Some(release) = release else {
            return 0.0;
        };
        let content = notes_height(
            &release.notes,
            measures::NOTES_LINE,
            measures::NOTES_SECTION_GAP,
            measures::NOTES_TITLE_GAP,
        ) + test_block_height(release.is_test);
        (content - measures::notes_visible_height()).max(0.0)
    }
}

/// Alto extra de la tarjeta en prueba: aviso más su aire (igual que en `notes`).
pub(crate) fn test_block_height(is_test: bool) -> f32 {
    if is_test {
        measures::NOTES_SECTION_GAP + measures::NOTES_LINE
    } else {
        0.0
    }
}
