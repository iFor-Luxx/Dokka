//! Estilos de Dokka: colores por tema, fuente y medidas.

pub mod branding;
mod measures;
mod palette;
mod theme;
mod theme_installer;
mod theme_updates;
mod themes;
pub mod typography;

pub use branding::{
    ABOUT_MODEL_NAME_DESKTOP, ABOUT_MODEL_NAME_PORTABLE, ABOUT_OS_NAME, ABOUT_OS_SECTION_TITLE,
    ABOUT_OS_VERSION_LABEL,
};

pub use measures::{
    background, battery_panel, control_center, control_gallery, control_menu, dock, entrance,
    gradual_blur, installer, launchpad, menu, menubar, menubar_tray, music_panel, nav_pill,
    network_language, popup, search, settings, tooltip, tray_glass, update_card, updates, volume,
};
pub use theme::{
    DockColors, IconColors, LaunchpadColors, MediaColors, MenuColors, MenubarColors, NavPillColors,
    PanelColors, SettingsColors, Theme, TooltipColors, TrayColors,
};
pub use theme_installer::InstallerColors;
pub use theme_updates::UpdateColors;
pub use themes::light;
