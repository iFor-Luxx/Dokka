//! Estado de la ventana: versión instalada, estado, hover y desplazamiento.

use dokka_components::window_controls::TrafficButtons;
use dokka_model::{UpdateStatus, Version};
use dokka_theme::{Theme, updates as measures};

use super::scrollbar::ScrollBar;
use super::texts::notes_height;

/// Rapidez de la animación al estirar o devolver la ventana (mayor, más rápido).
const ZOOM_SPEED: f32 = 16.0;

/// Control bajo el punto: semáforos o botones del pie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateControl {
    TrafficClose,
    TrafficMinimize,
    TrafficZoom,
    /// Barrita de desplazamiento de las novedades.
    ScrollThumb,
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
    pub height: PaintedF32,
    /// Transparencia de la barrita en pasos y si está ensanchada.
    pub bar: (u8, bool),
}

/// Ventana blanca de actualización.
#[derive(Debug)]
pub struct UpdateWindow {
    traffic: TrafficButtons,
    theme: Theme,
    current: Version,
    status: UpdateStatus,
    hovered: Option<UpdateControl>,
    pressed: Option<UpdateControl>,
    scroll: f32,
    zoomed: bool,
    max_height: f32,
    /// Alto que se dibuja ahora: va hacia `target_height` con suavidad.
    shown: f32,
    /// Alto de la ventana de Windows: no encoge hasta acabar la animación.
    frame: f32,
    /// Lo que está bajado el dibujo dentro de la ventana, yendo a cero.
    shift: f32,
    pub(crate) bar: ScrollBar,
}

impl UpdateWindow {
    /// `current` es la versión instalada hoy.
    pub fn new(theme: Theme, current: Version) -> Self {
        Self {
            traffic: TrafficButtons::new(&theme),
            theme,
            current,
            status: UpdateStatus::Idle,
            hovered: None,
            pressed: None,
            scroll: 0.0,
            zoomed: false,
            max_height: measures::HEIGHT,
            shown: measures::HEIGHT,
            frame: measures::HEIGHT,
            shift: 0.0,
            bar: ScrollBar::new(),
        }
    }

    /// Guarda el estado nuevo y vuelve arriba de las novedades.
    pub fn set_status(&mut self, status: &UpdateStatus) {
        self.status = status.clone();
        self.scroll = 0.0;
        self.bar = ScrollBar::new();
        self.hovered = None;
        self.pressed = None;
    }

    /// Alto máximo que cabe en la pantalla (lo da el shell antes de estirar).
    pub fn set_max_height(&mut self, height: f32) {
        self.max_height = height.max(measures::HEIGHT);
    }

    /// Estira la ventana para ver todas las novedades o la devuelve a su alto.
    pub fn toggle_zoom(&mut self) {
        self.zoomed = !self.zoomed;
        self.scroll = self.scroll.clamp(0.0, self.scroll_max());
    }

    /// Alto con el que se dibuja y se calculan los controles en este momento.
    pub(crate) fn layout_height(&self) -> f32 {
        self.shown
    }

    /// Alto lógico de la ventana de Windows: cabe el dibujo y el destino.
    /// Crece al momento y solo encoge cuando acaba la animación.
    pub fn window_height(&self) -> f32 {
        self.frame.max(self.shown).max(self.target_height())
    }

    /// Lo que baja el dibujo dentro de la ventana: la ventana sube si no cabía
    /// por abajo y el dibujo sigue donde estaba, volviendo despacio a su sitio.
    pub(crate) fn content_offset_y(&self) -> f32 {
        self.shift
    }

    /// El shell avisa de cuánto subió la ventana al estirarse.
    pub fn begin_shift(&mut self, shift: f32) {
        self.shift += shift.max(0.0);
    }

    /// `true` mientras el alto dibujado va hacia su destino.
    pub fn is_animating(&self) -> bool {
        (self.shown - self.target_height()).abs() > 0.5
            || self.frame > self.target_height() + 0.5
            || self.bar.is_animating()
    }

    /// Avanza la animación del alto; `true` si aún queda movimiento.
    pub fn advance(&mut self, seconds: f32) -> bool {
        self.bar.advance(seconds);
        let target = self.target_height();
        self.frame = self.frame.max(self.shown).max(target);
        let blend = 1.0 - (-seconds * ZOOM_SPEED).exp();
        self.shown += (target - self.shown) * blend;
        self.shift *= 1.0 - blend;
        if (self.shown - target).abs() <= 0.5 {
            self.shown = target;
            self.frame = target;
            self.shift = 0.0;
        }
        self.is_animating()
    }

    /// Alto lógico al que va la ventana: el normal, o el que enseña todas las novedades
    /// (sin pasar de la pantalla) si está estirada con una versión disponible.
    fn target_height(&self) -> f32 {
        if !self.zoomed || !matches!(self.status, UpdateStatus::Available(_)) {
            return measures::HEIGHT;
        }
        measures::height_for_notes(self.notes_content()).clamp(measures::HEIGHT, self.max_height)
    }

    /// Baja o sube las novedades; se queda dentro de lo que hay.
    pub fn scroll(&mut self, delta: f32) {
        self.scroll = (self.scroll + delta).clamp(0.0, self.scroll_max());
        self.bar.touch();
    }

    /// Lo ya dibujado, para repintar solo si cambió.
    pub fn painted(&self) -> PaintedUpdate {
        PaintedUpdate {
            status: self.status.clone(),
            current: self.current,
            hovered: self.hovered,
            pressed: self.pressed,
            scroll: PaintedF32(self.scroll),
            height: PaintedF32(self.shown),
            bar: (self.bar.alpha_step(), self.thumb_is_wide()),
        }
    }

    /// Semáforos de Preferencias, dibujados una sola vez.
    pub(crate) fn traffic(&self) -> &TrafficButtons {
        &self.traffic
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
        (self.notes_content() - measures::notes_visible_height(self.target_height())).max(0.0)
    }

    /// Alto de todas las novedades juntas, sin recortar.
    pub(crate) fn notes_content(&self) -> f32 {
        let Some(release) = self.status.release() else {
            return 0.0;
        };
        notes_height(
            &release.notes,
            measures::NOTES_LINE,
            measures::NOTES_SECTION_GAP,
            measures::NOTES_TITLE_GAP,
        ) + test_block_height(release.is_test)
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
