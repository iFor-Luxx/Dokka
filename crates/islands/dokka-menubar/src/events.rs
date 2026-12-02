/// Lo que la barra pide hacer al shell. Sin duplicar el dock:
/// el shell lo traduce a lo que ya hace `context_menu.rs` o a la plataforma.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MenubarAction {
    OpenSettings,
    ShowDesktop,
    TaskManager,
    LockScreen,
    Power,
    Restart,
    Quit,
    /// Fijar el volumen de 0 a 1 (clic o arrastre en el deslizador).
    VolumeSetLevel(f32),
    VolumeToggleMute,
    /// Fijar el brillo DDC de 0 a 1 (clic o arrastre en su deslizador).
    BrightnessSetLevel(f32),
    OpenSoundSettings,
    /// Elegir la salida con este índice de la lista guardada.
    ChooseOutput(usize),
    OpenNetworkSettings,
    /// Activar este idioma en la app que estaba al frente.
    ChooseLanguage(u64),
    OpenLanguageSettings,
    MusicPrevious,
    MusicToggle,
    MusicNext,
    TaskView,
    Project,
    Calculator,
    ScreenClip,
    Clock,
    /// Orden, tamaños y ocultos del centro: los guarda el shell por el mismo
    /// camino que Preferencias y actualiza su copia para no devolverlos.
    ControlsChanged(dokka_model::ControlArrangement),
    /// Encender ese icono en la barra (viene de su control del centro, con
    /// `ControlItem::bar_item`); si ya está encendido no hace nada y el orden
    /// de la barra no cambia.
    ShowInMenubar(dokka_model::MenubarItem),
    /// Poner este interruptor en este valor (del Centro de control); la isla
    /// ya adelantó el estado y el shell confirma con la lectura real.
    ToggleSystem(dokka_model::SystemToggle, bool),
    /// Abrir el resultado visible con este índice.
    SearchOpen(usize),
    /// Clic izquierdo en una app en segundo plano: activarla.
    TrayActivate(dokka_model::TrayItemId),
    /// Clic derecho en una app en segundo plano: su menú propio.
    TrayMenu(dokka_model::TrayItemId),
}
