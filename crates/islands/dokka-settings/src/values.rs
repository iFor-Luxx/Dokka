use dokka_components::slider::Swell;
use dokka_model::Preferences;

use super::general::PageNow;
use super::logic::SliderTarget;
use super::menubar_drag::MenubarDrag;
use super::painted::PaintedControl;

/// Valores reales que muestra el contenido: lo vigente más el arrastre.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ContentValues {
    pub preferences: Preferences,
    pub taskbar_auto: bool,
    /// Deslizador a medias, si hay alguno agarrado.
    pub drag: Option<SliderTarget>,
    /// Valor de 0 a 1 del deslizador agarrado.
    pub drag_value: f32,
    /// Gota de cada deslizador del Dock (0 tamaño, 1 cantidad).
    pub slider_swells: [Swell; 2],
    /// Fila de la barra a medias, si hay alguna agarrada.
    pub reorder: Option<MenubarDrag>,
    /// Control bajo el cursor, para repintar su hover.
    pub control: Option<PaintedControl>,
    /// Fecha y hora que muestra "Fecha y hora", si el shell ya la pasó.
    pub now: Option<PageNow>,
}

impl Default for ContentValues {
    fn default() -> Self {
        Self {
            preferences: Preferences::default(),
            taskbar_auto: false,
            drag: None,
            drag_value: 0.0,
            slider_swells: Default::default(),
            reorder: None,
            control: None,
            now: None,
        }
    }
}

impl ContentValues {
    /// Recuerda lo vigente antes de mostrar: el shell lo llama al abrir.
    pub(crate) fn set_values(&mut self, preferences: Preferences, taskbar_auto: bool) {
        self.preferences = preferences;
        self.taskbar_auto = taskbar_auto;
        self.drag = None;
        self.slider_swells = Default::default();
        self.reorder = None;
        self.control = None;
        self.now = None;
    }
}
