//! Tipos del dominio de Dokka, sin dependencias de plataforma.

mod app_id;
mod app_info;
mod app_window;
mod battery_style;
mod control_arrangement;
mod control_bar_item;
mod control_item;
mod device_battery;
mod dock_app;
mod open_window;
mod preferences;
mod system_info;
mod system_status;
mod system_toggle;
mod tray_item;
mod update;
mod window_id;

pub use app_id::AppId;
pub use app_info::AppInfo;
pub use app_window::AppWindow;
pub use battery_style::{BatteryBarStyle, BatteryPanelStyle};
pub use control_arrangement::{ControlArrangement, ControlSize};
pub use control_item::{ControlItem, HiddenControls};
pub use device_battery::{BatteryKind, DeviceBattery};
pub use dock_app::DockApp;
pub use open_window::OpenWindow;
pub use preferences::{
    DOCK_ICON_SCALE_RANGE, DOCK_MAGNIFICATION_RANGE, DockPosition, DockPreferences,
    GeneralPreferences, MenubarItem, MenubarPreferences, Preferences, UpdatePreferences,
};
pub use system_info::{
    DateTimeSummary, LocaleSummary, OtherDisk, StorageBreakdown, SystemSummary, bytes_in_gb,
};
pub use system_status::{
    AudioOutput, KeyboardLanguage, NetworkKind, NetworkState, NowPlayingInfo, VolumeState,
};
pub use system_toggle::{SystemToggle, SystemToggleStates};
pub use tray_item::{TrayItem, TrayItemId};
pub use update::{NoteLine, UpdateFailure, UpdateNotice, UpdateRelease, UpdateStatus, Version};
pub use window_id::WindowId;
