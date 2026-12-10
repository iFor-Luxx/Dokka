//! Parte de la barra superior en `preferences.txt`: qué iconos se ven y en
//! qué orden (`menubar.order=volume,network,...`).
//!
//! Claves `menubar.*`; lo desconocido o mal escrito se ignora y queda de
//! fábrica. El orden incompleto, repetido o mal escrito conserva los válidos
//! en su orden y añade los que falten en el orden de fábrica.

use dokka_model::{
    BatteryBarStyle, BatteryPanelStyle, ControlItem, HiddenControls, MenubarItem, Preferences,
};

use super::preferences_control_cells::{format_control_cells, parse_control_cells};
use super::preferences_file::{format_bool, parse_bool};

/// Nombre guardado de cada icono, en minúsculas y sin espacios.
pub(crate) fn item_name(item: MenubarItem) -> &'static str {
    match item {
        MenubarItem::Battery => "battery",
        MenubarItem::Volume => "volume",
        MenubarItem::Network => "network",
        MenubarItem::Music => "music",
        MenubarItem::BackgroundApps => "background_apps",
        MenubarItem::Language => "language",
        MenubarItem::Search => "search",
        MenubarItem::ControlCenter => "control_center",
    }
}

/// Icono con este nombre guardado, si está bien escrito.
fn item_from_name(name: &str) -> Option<MenubarItem> {
    match name {
        "battery" => Some(MenubarItem::Battery),
        "volume" => Some(MenubarItem::Volume),
        "network" => Some(MenubarItem::Network),
        "music" => Some(MenubarItem::Music),
        "background_apps" => Some(MenubarItem::BackgroundApps),
        "language" => Some(MenubarItem::Language),
        "search" => Some(MenubarItem::Search),
        "control_center" => Some(MenubarItem::ControlCenter),
        _ => None,
    }
}

/// Orden leído de `menubar.order`: los válidos en su orden y los que falten
/// en el orden de fábrica. Lo repetido vale una vez; lo mal escrito se
/// ignora y nunca falla.
pub(crate) fn parse_order(value: &str) -> [MenubarItem; 8] {
    let mut kept: Vec<MenubarItem> = Vec::with_capacity(8);
    for part in value.split(',') {
        let Some(item) = item_from_name(part.trim()) else {
            continue;
        };
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    for item in MenubarItem::FACTORY_ORDER {
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    let mut order = MenubarItem::FACTORY_ORDER;
    for (slot, item) in kept.into_iter().take(8).enumerate() {
        order[slot] = item;
    }
    order
}

/// Orden para escribir: ocho nombres separados por comas.
fn format_order(order: &[MenubarItem; 8]) -> String {
    order
        .iter()
        .copied()
        .map(item_name)
        .collect::<Vec<_>>()
        .join(",")
}

/// Ocultos leídos de `menubar.hidden_controls`: nombres en minúsculas
/// separados por comas; lo desconocido se ignora y vacío es nada oculto.
pub(crate) fn parse_hidden(value: &str) -> HiddenControls {
    let mut hidden = HiddenControls::empty();
    for part in value.split(',') {
        let name = part.trim();
        if name.is_empty() {
            continue;
        }
        if let Some(item) = ControlItem::from_name(name) {
            hidden.insert(item);
        }
    }
    hidden
}

/// Ocultos para escribir: nombres en el orden de fábrica, sin lo visible.
fn format_hidden(hidden: HiddenControls) -> String {
    ControlItem::FACTORY_ORDER
        .into_iter()
        .filter(|item| hidden.contains(*item))
        .map(ControlItem::name)
        .collect::<Vec<_>>()
        .join(",")
}

/// Estilo de la batería en la barra leído de `menubar.battery_bar`:
/// `icon` solo icono, `percent` con porcentaje. Lo desconocido deja el defecto.
fn parse_battery_bar(value: &str) -> Option<BatteryBarStyle> {
    match value {
        "icon" => Some(BatteryBarStyle::Icon),
        "percent" => Some(BatteryBarStyle::IconAndPercent),
        _ => None,
    }
}

/// Estilo para escribir: `icon` o `percent`.
fn format_battery_bar(style: BatteryBarStyle) -> String {
    match style {
        BatteryBarStyle::Icon => "icon".to_owned(),
        BatteryBarStyle::IconAndPercent => "percent".to_owned(),
    }
}

/// Estilo del panel leído de `menubar.battery_panel`: `rings` o `list`.
/// Lo desconocido deja el defecto.
fn parse_battery_panel(value: &str) -> Option<BatteryPanelStyle> {
    match value {
        "rings" => Some(BatteryPanelStyle::Rings),
        "list" => Some(BatteryPanelStyle::List),
        _ => None,
    }
}

/// Estilo del panel para escribir: `rings` o `list`.
fn format_battery_panel(style: BatteryPanelStyle) -> String {
    match style {
        BatteryPanelStyle::Rings => "rings".to_owned(),
        BatteryPanelStyle::List => "list".to_owned(),
    }
}

/// Aplica una clave de la barra; `true` si era de la barra.
pub(crate) fn apply_menubar(preferences: &mut Preferences, key: &str, value: &str) -> bool {
    match key {
        "menubar.battery" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.battery = parsed;
            }
            true
        }
        "menubar.volume" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.volume = parsed;
            }
            true
        }
        "menubar.network" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.network = parsed;
            }
            true
        }
        "menubar.music" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.music = parsed;
            }
            true
        }
        "menubar.language" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.language = parsed;
            }
            true
        }
        "menubar.search" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.search = parsed;
            }
            true
        }
        "menubar.control_center" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.control_center = parsed;
            }
            true
        }
        "menubar.background_apps" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.background_apps = parsed;
            }
            true
        }
        "menubar.order" => {
            preferences.menubar.order = parse_order(value);
            true
        }
        "menubar.hidden_controls" => {
            preferences.menubar.hidden_controls = parse_hidden(value);
            true
        }
        "menubar.control_cells" => {
            preferences.menubar.control_cells = parse_control_cells(value);
            true
        }
        "menubar.battery_bar" => {
            if let Some(style) = parse_battery_bar(value) {
                preferences.menubar.battery_bar = style;
            }
            true
        }
        "menubar.battery_panel" => {
            if let Some(style) = parse_battery_panel(value) {
                preferences.menubar.battery_panel = style;
            }
            true
        }
        "menubar.battery_receivers" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.battery_receivers = parsed;
            }
            true
        }
        "menubar.battery_energy" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.battery_energy = parsed;
            }
            true
        }
        "menubar.volume_apps" => {
            if let Some(parsed) = parse_bool(value) {
                preferences.menubar.volume_apps = parsed;
            }
            true
        }
        _ => false,
    }
}

/// Líneas de la barra en orden estable para escribir el archivo.
pub(crate) fn render_menubar(preferences: &Preferences) -> Vec<(&'static str, String)> {
    vec![
        ("menubar.battery", format_bool(preferences.menubar.battery)),
        ("menubar.volume", format_bool(preferences.menubar.volume)),
        ("menubar.network", format_bool(preferences.menubar.network)),
        ("menubar.music", format_bool(preferences.menubar.music)),
        (
            "menubar.language",
            format_bool(preferences.menubar.language),
        ),
        ("menubar.search", format_bool(preferences.menubar.search)),
        (
            "menubar.control_center",
            format_bool(preferences.menubar.control_center),
        ),
        (
            "menubar.background_apps",
            format_bool(preferences.menubar.background_apps),
        ),
        ("menubar.order", format_order(&preferences.menubar.order)),
        (
            "menubar.hidden_controls",
            format_hidden(preferences.menubar.hidden_controls),
        ),
        (
            "menubar.control_cells",
            format_control_cells(preferences.menubar.control_cells),
        ),
        (
            "menubar.battery_bar",
            format_battery_bar(preferences.menubar.battery_bar),
        ),
        (
            "menubar.battery_panel",
            format_battery_panel(preferences.menubar.battery_panel),
        ),
        (
            "menubar.battery_receivers",
            format_bool(preferences.menubar.battery_receivers),
        ),
        (
            "menubar.battery_energy",
            format_bool(preferences.menubar.battery_energy),
        ),
        (
            "menubar.volume_apps",
            format_bool(preferences.menubar.volume_apps),
        ),
    ]
}
