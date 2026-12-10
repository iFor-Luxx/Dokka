//! Lo que el usuario puede ajustar desde Preferencias.

use super::battery_style::{BatteryBarStyle, BatteryPanelStyle};
use super::control_cells::ControlCells;
use super::control_item::HiddenControls;

/// Límites de los multiplicadores del dock, sobre las medidas del tema (1.0).
pub const DOCK_ICON_SCALE_RANGE: (f32, f32) = (0.75, 1.5);
pub const DOCK_MAGNIFICATION_RANGE: (f32, f32) = (0.5, 1.5);

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Preferences {
    pub dock: DockPreferences,
    pub menubar: MenubarPreferences,
    pub general: GeneralPreferences,
    pub updates: UpdatePreferences,
}

/// Cómo busca Dokka sus versiones nuevas.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UpdatePreferences {
    /// Buscar al abrir Dokka y una vez al día.
    pub automatic: bool,
    /// Ofrecer también las versiones de prueba.
    pub test_versions: bool,
}

impl Default for UpdatePreferences {
    fn default() -> Self {
        Self {
            automatic: true,
            test_versions: false,
        }
    }
}

/// Ajustes propios de Dokka de fecha, hora e idioma: lo que cambia Windows
/// se abre con un botón y nunca se guarda aquí.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GeneralPreferences {
    /// Reloj de la barra y hora del dock en 24 horas (si no, en 12).
    pub hour_24: bool,
    /// La semana del calendario (barra y dock) empieza en lunes (si no, en domingo).
    pub week_starts_monday: bool,
}

impl Default for GeneralPreferences {
    fn default() -> Self {
        Self {
            hour_24: true,
            week_starts_monday: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DockPreferences {
    /// Multiplica el tamaño de los iconos del tema.
    pub icon_scale: f32,
    /// Lupa al pasar el cursor.
    pub magnification: bool,
    /// Multiplica cuánto amplía la lupa respecto al tema.
    pub magnification_strength: f32,
    /// Vistas previas de ventanas al pasar el cursor.
    pub previews: bool,
    /// Rebote del icono al abrir una app.
    pub animate_launch: bool,
    /// Punto bajo las apps abiertas.
    pub show_indicators: bool,
    /// El dock baja con una app a pantalla completa y queda la línea.
    pub auto_hide: bool,
    /// Borde de la pantalla donde vive el dock.
    pub position: DockPosition,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DockPosition {
    Left,
    #[default]
    Bottom,
    Right,
}

impl Default for DockPreferences {
    fn default() -> Self {
        Self {
            icon_scale: 1.0,
            magnification: true,
            magnification_strength: 1.0,
            previews: true,
            animate_launch: true,
            show_indicators: true,
            auto_hide: false,
            position: DockPosition::Bottom,
        }
    }
}

/// Qué iconos muestra la parte derecha de la barra superior.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenubarPreferences {
    pub battery: bool,
    pub volume: bool,
    pub network: bool,
    pub music: bool,
    pub language: bool,
    pub search: bool,
    pub control_center: bool,
    /// Iconos de las apps en segundo plano; apagado, Dokka no toca la bandeja.
    pub background_apps: bool,
    /// Cómo se ve el icono de batería en la barra.
    pub battery_bar: BatteryBarStyle,
    /// Cómo se ve el contenido del panel de batería.
    pub battery_panel: BatteryPanelStyle,
    /// Consultas a accesorios por receptor USB; apagado solo lee el equipo.
    pub battery_receivers: bool,
    /// Energía y modos con sus apps (portátiles); apagado no se consulta nada.
    pub battery_energy: bool,
    /// Volumen por app en "Opciones avanzadas"; apagado no se consulta nada.
    pub volume_apps: bool,
    /// Orden de izquierda a derecha en la barra; cada icono aparece una vez.
    /// La hora no se ordena: va siempre al final.
    pub order: [MenubarItem; 8],
    /// Controles del centro ocultos; las demás piezas dejan sus casillas.
    pub hidden_controls: HiddenControls,
    /// Casilla propia de cada pieza del centro; de fábrica al empezar.
    pub control_cells: ControlCells,
}

/// Un icono ordenable de la parte derecha de la barra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenubarItem {
    Battery,
    Volume,
    Network,
    Music,
    BackgroundApps,
    Language,
    Search,
    ControlCenter,
}

impl MenubarItem {
    /// Orden de fábrica, de izquierda a derecha.
    pub const FACTORY_ORDER: [Self; 8] = [
        Self::Battery,
        Self::Volume,
        Self::Network,
        Self::Music,
        Self::BackgroundApps,
        Self::Language,
        Self::Search,
        Self::ControlCenter,
    ];
}

impl Default for MenubarPreferences {
    fn default() -> Self {
        Self {
            battery: true,
            volume: true,
            network: true,
            music: true,
            language: true,
            search: true,
            control_center: true,
            background_apps: true,
            battery_bar: BatteryBarStyle::Icon,
            battery_panel: BatteryPanelStyle::List,
            battery_receivers: true,
            battery_energy: true,
            volume_apps: true,
            order: MenubarItem::FACTORY_ORDER,
            hidden_controls: HiddenControls::empty(),
            control_cells: ControlCells::default(),
        }
    }
}
