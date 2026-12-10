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
    pub volume_menu_motion: u32,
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
