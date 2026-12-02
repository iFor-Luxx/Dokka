//! Controles del Centro de control y qué conjunto está oculto.
//!
//! `ControlItem` es cada pieza en su orden de fábrica; `HiddenControls` es
//! el conjunto de ocultos como máscara de bits (`Copy`, pequeño).

/// Cada pieza del Centro de control, en su orden de fábrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlItem {
    Network,
    Music,
    Desktop,
    Lock,
    Settings,
    TaskView,
    Project,
    Brightness,
    Sound,
    Calculator,
    ScreenClip,
    Clock,
    TaskManager,
    DarkMode,
    Bluetooth,
    AirplaneMode,
    BatterySaver,
    DoNotDisturb,
    KeepAwake,
}

impl ControlItem {
    /// Cuántas piezas hay en total (índices de `0` a `COUNT - 1`).
    pub const COUNT: usize = 19;

    /// Las piezas añadidas después (interruptores del sistema): de fábrica
    /// empiezan ocultas; el usuario las añade desde la galería.
    pub const EXTRAS: [Self; 6] = [
        Self::DarkMode,
        Self::Bluetooth,
        Self::AirplaneMode,
        Self::BatterySaver,
        Self::DoNotDisturb,
        Self::KeepAwake,
    ];

    /// Orden de fábrica, de arriba a abajo en la rejilla llena.
    pub const FACTORY_ORDER: [Self; Self::COUNT] = [
        Self::Network,
        Self::Music,
        Self::Desktop,
        Self::Lock,
        Self::Settings,
        Self::TaskView,
        Self::Project,
        Self::Brightness,
        Self::Sound,
        Self::Calculator,
        Self::ScreenClip,
        Self::Clock,
        Self::TaskManager,
        Self::DarkMode,
        Self::Bluetooth,
        Self::AirplaneMode,
        Self::BatterySaver,
        Self::DoNotDisturb,
        Self::KeepAwake,
    ];

    /// `true` si es una de las piezas añadidas después.
    pub fn is_extra(self) -> bool {
        Self::EXTRAS.contains(&self)
    }

    /// Nombre guardado en `menubar.hidden_controls` / `control_order` /
    /// `control_sizes`, en minúsculas.
    pub fn name(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Music => "music",
            Self::Desktop => "desktop",
            Self::Lock => "lock",
            Self::Settings => "settings",
            Self::TaskView => "task_view",
            Self::Project => "project",
            Self::Brightness => "brightness",
            Self::Sound => "sound",
            Self::Calculator => "calculator",
            Self::ScreenClip => "screen_clip",
            Self::Clock => "clock",
            Self::TaskManager => "task_manager",
            Self::DarkMode => "dark_mode",
            Self::Bluetooth => "bluetooth",
            Self::AirplaneMode => "airplane_mode",
            Self::BatterySaver => "battery_saver",
            Self::DoNotDisturb => "do_not_disturb",
            Self::KeepAwake => "keep_awake",
        }
    }

    /// Pieza con este nombre guardado, si está bien escrita.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "network" => Some(Self::Network),
            "music" => Some(Self::Music),
            "desktop" => Some(Self::Desktop),
            "lock" => Some(Self::Lock),
            "settings" => Some(Self::Settings),
            "task_view" => Some(Self::TaskView),
            "project" => Some(Self::Project),
            "brightness" => Some(Self::Brightness),
            "sound" => Some(Self::Sound),
            "calculator" => Some(Self::Calculator),
            "screen_clip" => Some(Self::ScreenClip),
            "clock" => Some(Self::Clock),
            "task_manager" => Some(Self::TaskManager),
            "dark_mode" => Some(Self::DarkMode),
            "bluetooth" => Some(Self::Bluetooth),
            "airplane_mode" => Some(Self::AirplaneMode),
            "battery_saver" => Some(Self::BatterySaver),
            "do_not_disturb" => Some(Self::DoNotDisturb),
            "keep_awake" => Some(Self::KeepAwake),
            _ => None,
        }
    }
}

/// Conjunto de controles ocultos, como máscara de bits. Vacío por defecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HiddenControls(u32);

impl HiddenControls {
    /// Sin nada oculto.
    pub fn empty() -> Self {
        Self(0)
    }

    /// `true` si este control está oculto.
    pub fn contains(self, item: ControlItem) -> bool {
        self.0 & (1 << (item as u32)) != 0
    }

    /// Oculta este control.
    pub fn insert(&mut self, item: ControlItem) {
        self.0 |= 1 << (item as u32);
    }

    /// Vuelve a mostrar este control.
    pub fn remove(&mut self, item: ControlItem) {
        self.0 &= !(1 << (item as u32));
    }
}
