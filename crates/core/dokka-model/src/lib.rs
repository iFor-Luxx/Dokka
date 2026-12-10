//! Tipos del dominio de Dokka, sin dependencias de plataforma.

mod app_id;
mod app_info;
mod app_window;
mod audio_app;
mod battery_style;
mod control_cells;
mod control_cells_flow;
mod control_item;
mod device_battery;
mod dock_app;
mod energy;
mod open_window;
mod preferences;
mod system_info;
mod system_status;
mod tray_item;
mod update;
mod window_id;

pub use app_id::AppId;
pub use app_info::AppInfo;
pub use app_window::AppWindow;
pub use audio_app::AudioApp;
pub use battery_style::{BatteryBarStyle, BatteryPanelStyle};
pub use control_cells::{ControlCell, ControlCells};
pub use control_item::{ControlItem, HiddenControls};
pub use device_battery::{BatteryKind, DeviceBattery};
pub use dock_app::DockApp;
pub use energy::{EnergyApp, EnergyMode, EnergyState};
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
pub use tray_item::{TrayItem, TrayItemId};
pub use update::{NoteLine, UpdateFailure, UpdateNotice, UpdateRelease, UpdateStatus, Version};
pub use window_id::WindowId;
