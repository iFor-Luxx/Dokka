//! Preferencias guardadas del usuario.

mod onboarding_marker;
mod pinned_apps_file;
mod preferences_control_order;
mod preferences_dock;
mod preferences_file;
mod preferences_general;
mod preferences_menubar;
mod preferences_updates;
mod taskbar_autohide_marker;
mod taskbar_mode;
mod update_notice_marker;

pub use onboarding_marker::OnboardingMarker;
pub use pinned_apps_file::PinnedAppsFile;
pub use preferences_file::{PreferencesFile, apply_preference_lines};
pub use taskbar_autohide_marker::TaskbarAutohideMarker;
pub use taskbar_mode::{TaskbarMode, TaskbarModeFile};
pub use update_notice_marker::{SNOOZE_SECS as UPDATE_SNOOZE_SECS, UpdateNoticeMarker};
