//! Huella de la barra ya dibujada: el shell solo repinta si cambia.
//!
//! Vive aquí para no exponer los tipos del componente. La carátula se
//! compara por identidad (`Arc::ptr_eq`): el monitor reutiliza el mismo
//! `Arc` mientras no cambia la canción, así que comparar su contenido
//! (64 KiB por `Tick`) sería trabajo inútil.

use std::sync::Arc;

use dokka_components::background_panel::BackgroundHit;
use dokka_components::battery_panel::BatteryHit as BatteryPanelHit;
use dokka_components::language_panel::LanguageEntry;
use dokka_components::language_panel::LanguageHit;
use dokka_components::music_panel::MusicTrack;
use dokka_components::network_panel::NetworkHit;
use dokka_components::update_card::UpdateCardHit;
use dokka_components::volume_panel::VolumePanelHit;
use dokka_model::{
    AudioOutput, DeviceBattery, EnergyState, MenubarPreferences, NetworkKind, TrayItemId,
    UpdateNotice,
};
use dokka_scene::Bitmap;

use super::logic::TrayKind;
use dokka_components::nav_pill::NavHalf;

/// Huella de la barra ya dibujada: app, hora, hoy, idioma, aperturas,
/// resaltados, mes, píldora y los datos que muestra cada panel.
#[derive(Debug, Clone)]
pub struct MenubarPainted {
    pub app: String,
    pub clock: String,
    pub today: (u16, u16, u16),
    pub language: String,
    pub shown: MenubarPreferences,
    pub control_editing: bool,
    pub gallery_category: usize,
    pub gallery_query: String,
    pub gallery_list_scroll: f32,
    pub gallery_grid_scroll: f32,
    pub gallery_cursor: bool,
    pub menu_open: bool,
    pub icon_hovered: bool,
    pub highlighted: Option<usize>,
    pub calendar_open: bool,
    pub month_offset: i32,
    pub nav_hovered: Option<NavHalf>,
    pub clock_hovered: bool,
    pub tray_open: Option<TrayKind>,
    pub tray_hovered: Option<TrayKind>,
    /// Salida del centro por piezas en curso: estable mientras dura, no pide
    /// repintar por fotograma (la anima Composition).
    pub control_closing: bool,
    /// Paso del movimiento de piezas en modo editar: cambia en cada
    /// fotograma mientras algo se desliza o aterriza.
    pub control_motion: u32,
    pub volume_level: f32,
    pub volume_muted: bool,
    pub brightness: Option<f32>,
    pub volume_hovered: Option<VolumePanelHit>,
    pub audio_outputs: Vec<AudioOutput>,
    pub volume_swell_lift: f32,
    pub control_volume_swell_lift: f32,
    pub control_brightness_swell_lift: f32,
    pub volume_mute_position: f32,
    pub volume_mute_lift: f32,
    pub volume_mixer_open: f32,
    pub volume_held: Option<usize>,
    pub volume_apps: Vec<dokka_model::AudioApp>,
    pub volume_app_icons: Vec<Option<Arc<Bitmap>>>,
    pub volume_menu_app: Option<usize>,
    pub volume_menu_highlighted: Option<usize>,
    pub volume_menu_open: bool,
    pub volume_menu_visible: bool,
    pub volume_menu_settled: bool,
    pub volume_menu_plate: Option<f32>,
    pub volume_menu_flex: (f32, f32, f32),
    pub network_kind: NetworkKind,
    pub network_name: String,
    pub network_online: bool,
    pub network_vpn: Option<String>,
    pub network_hovered: Option<NetworkHit>,
    pub languages: Vec<LanguageEntry>,
    pub language_hovered: Option<LanguageHit>,
    pub track: Option<MusicTrack>,
    pub artwork: Option<Arc<Bitmap>>,
    pub batteries: Vec<DeviceBattery>,
    pub energy: EnergyState,
    pub app_icons: Vec<Option<Arc<Bitmap>>>,
    pub battery_highlighted: Option<BatteryPanelHit>,
    pub background_ids: Vec<TrayItemId>,
    pub background_names: Vec<String>,
    pub background_icons: Vec<Option<Arc<Bitmap>>>,
    pub background_hovered: Option<BackgroundHit>,
    pub search_query: String,
    pub search_results: Vec<String>,
    pub search_highlighted: Option<usize>,
    pub search_cursor: bool,
    /// Aviso de actualización pendiente, si hay alguno.
    pub update_notice: Option<UpdateNotice>,
    /// Tarjeta de aviso abierta bajo el icono.
    pub update_open: bool,
    /// Cursor sobre el icono de actualización.
    pub update_hovered: bool,
    /// Botón de la tarjeta bajo el cursor, si lo hay.
    pub update_button: Option<UpdateCardHit>,
    /// La semana del calendario empieza en lunes.
    pub week_monday: bool,
}

impl PartialEq for MenubarPainted {
    fn eq(&self, other: &Self) -> bool {
        self.app == other.app
            && self.clock == other.clock
            && self.today == other.today
            && self.language == other.language
            && self.shown == other.shown
            && self.control_editing == other.control_editing
            && self.gallery_category == other.gallery_category
            && self.gallery_query == other.gallery_query
            && self.gallery_list_scroll == other.gallery_list_scroll
            && self.gallery_grid_scroll == other.gallery_grid_scroll
            && self.gallery_cursor == other.gallery_cursor
            && self.menu_open == other.menu_open
            && self.icon_hovered == other.icon_hovered
            && self.highlighted == other.highlighted
            && self.calendar_open == other.calendar_open
            && self.month_offset == other.month_offset
            && self.nav_hovered == other.nav_hovered
            && self.clock_hovered == other.clock_hovered
            && self.tray_open == other.tray_open
            && self.tray_hovered == other.tray_hovered
            && self.control_closing == other.control_closing
            && self.control_motion == other.control_motion
            && self.volume_level == other.volume_level
            && self.volume_muted == other.volume_muted
            && self.brightness == other.brightness
            && self.volume_hovered == other.volume_hovered
            && self.audio_outputs == other.audio_outputs
            && self.volume_swell_lift == other.volume_swell_lift
            && self.control_volume_swell_lift == other.control_volume_swell_lift
            && self.control_brightness_swell_lift == other.control_brightness_swell_lift
            && self.volume_mute_position == other.volume_mute_position
            && self.volume_mute_lift == other.volume_mute_lift
            && self.volume_mixer_open == other.volume_mixer_open
            && self.volume_held == other.volume_held
            && self.volume_apps == other.volume_apps
            && same_icons(&self.volume_app_icons, &other.volume_app_icons)
            && self.volume_menu_app == other.volume_menu_app
            && self.volume_menu_highlighted == other.volume_menu_highlighted
            && self.volume_menu_open == other.volume_menu_open
            && self.volume_menu_visible == other.volume_menu_visible
            && self.volume_menu_settled == other.volume_menu_settled
            && self.volume_menu_plate == other.volume_menu_plate
            && self.volume_menu_flex == other.volume_menu_flex
            && self.network_kind == other.network_kind
            && self.network_name == other.network_name
            && self.network_online == other.network_online
            && self.network_vpn == other.network_vpn
            && self.network_hovered == other.network_hovered
            && self.languages == other.languages
            && self.language_hovered == other.language_hovered
            && self.track == other.track
            && same_artwork(&self.artwork, &other.artwork)
            && self.batteries == other.batteries
            && self.energy == other.energy
            && same_icons(&self.app_icons, &other.app_icons)
            && self.battery_highlighted == other.battery_highlighted
            && self.background_ids == other.background_ids
            && self.background_names == other.background_names
            && same_icons(&self.background_icons, &other.background_icons)
            && self.background_hovered == other.background_hovered
            && self.search_query == other.search_query
            && self.search_results == other.search_results
            && self.search_highlighted == other.search_highlighted
            && self.search_cursor == other.search_cursor
            && self.update_notice == other.update_notice
            && self.update_open == other.update_open
            && self.update_hovered == other.update_hovered
            && self.update_button == other.update_button
            && self.week_monday == other.week_monday
    }
}

/// `true` si es la misma carátula: el mismo objeto en memoria.
/// Un `Arc` distinto, aunque con los mismos píxeles, pide repintar.
fn same_artwork(first: &Option<Arc<Bitmap>>, second: &Option<Arc<Bitmap>>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => Arc::ptr_eq(first, second),
        (None, None) => true,
        _ => false,
    }
}

/// `true` si son los mismos iconos: mismo objeto por fila, sin comparar píxeles.
fn same_icons(first: &[Option<Arc<Bitmap>>], second: &[Option<Arc<Bitmap>>]) -> bool {
    if first.len() != second.len() {
        return false;
    }
    first
        .iter()
        .zip(second.iter())
        .all(|(a, b)| same_artwork(a, b))
}

impl crate::Menubar {
    /// Huella de lo dibujado: el shell solo repinta si cambia.
    pub fn painted(&self) -> MenubarPainted {
        MenubarPainted {
            app: self.app_name.clone(),
            clock: self.clock.clone(),
            today: self.today,
            language: self.language_code.clone(),
            shown: self.shown,
            control_editing: self.control_editing,
            gallery_category: self.gallery_category,
            gallery_query: self.gallery_query.clone(),
            gallery_list_scroll: self.gallery_list_scroll,
            gallery_grid_scroll: self.gallery_grid_scroll,
            gallery_cursor: self.gallery_cursor,
            menu_open: self.menu.is_some(),
            icon_hovered: self.icon_hovered,
            highlighted: self.highlighted(),
            calendar_open: self.calendar.is_some(),
            month_offset: self.calendar_month_offset(),
            nav_hovered: self.nav_hovered,
            clock_hovered: self.clock_hovered,
            tray_open: self.tray_kind(),
            tray_hovered: self.tray_hovered,
            control_closing: self.is_control_closing(),
            control_motion: self.control_motion.serial(),
            volume_level: self.volume.level,
            volume_muted: self.volume.is_muted,
            brightness: self.brightness,
            volume_hovered: self.volume_hovered,
            audio_outputs: self.audio_outputs.clone(),
            volume_swell_lift: self.volume_swell.lift(),
            control_volume_swell_lift: self.control_volume_swell.lift(),
            control_brightness_swell_lift: self.control_brightness_swell.lift(),
            volume_mute_position: self.volume_mute.position(),
            volume_mute_lift: self.volume_mute.lift(),
            volume_mixer_open: self.volume_mixer_open.value(),
            volume_held: self.volume_held,
            volume_apps: self.audio_apps.clone(),
            volume_app_icons: self.volume_app_icons.clone(),
            volume_menu_app: self.volume_menu.as_ref().map(|menu| menu.app),
            volume_menu_highlighted: self.volume_menu.as_ref().and_then(|menu| menu.highlighted),
            volume_menu_open: self
                .volume_menu
                .as_ref()
                .is_some_and(|menu| menu.drop.is_open()),
            volume_menu_visible: self
                .volume_menu
                .as_ref()
                .is_some_and(|m| m.drop.is_visible()),
            volume_menu_settled: self
                .volume_menu
                .as_ref()
                .is_some_and(|m| m.drop.is_settled()),
            volume_menu_plate: self.volume_menu.as_ref().and_then(|menu| menu.plate),
            volume_menu_flex: self
                .volume_menu
                .as_ref()
                .map(|m| m.flex)
                .unwrap_or((1.0, 0.0, 0.0)),
            network_kind: self.network.kind,
            network_name: self.network.name.clone(),
            network_online: self.network.has_internet,
            network_vpn: self.network.vpn.clone(),
            network_hovered: self.network_hovered,
            languages: self.languages.clone(),
            language_hovered: self.language_hovered,
            track: self.track.clone(),
            artwork: self.artwork.clone(),
            batteries: self.batteries.clone(),
            energy: self.energy.clone(),
            app_icons: self
                .energy_apps
                .iter()
                .map(|app| app.icon.clone())
                .collect(),
            battery_highlighted: self.battery_highlighted,
            background_ids: self.background_apps.iter().map(|app| app.id).collect(),
            background_names: self
                .background_apps
                .iter()
                .map(|app| app.name.clone())
                .collect(),
            background_icons: self
                .background_apps
                .iter()
                .map(|app| app.icon.clone())
                .collect(),
            background_hovered: self.background_hovered,
            search_query: self.search_query.clone(),
            search_results: self
                .search_results
                .iter()
                .map(|item| item.name.clone())
                .collect(),
            search_highlighted: self.search_highlighted,
            search_cursor: self.search_cursor,
            update_notice: self.update_notice.clone(),
            update_open: self.update_panel.is_some(),
            update_hovered: self.update_hovered,
            update_button: self.update_button,
            week_monday: self.week_monday,
        }
    }
}
