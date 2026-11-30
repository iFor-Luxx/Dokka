//! Preferencias guardadas del usuario.

mod onboarding_marker;
mod pinned_apps_file;
mod preferences_dock;
mod preferences_file;
mod preferences_general;
mod preferences_menubar;
mod taskbar_mode;

pub use onboarding_marker::OnboardingMarker;
pub use pinned_apps_file::PinnedAppsFile;
pub use preferences_file::{PreferencesFile, apply_preference_lines};
pub use taskbar_mode::{TaskbarMode, TaskbarModeFile};
