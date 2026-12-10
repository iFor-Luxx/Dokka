//! Aplica el valor final del interruptor por el mismo camino de hoy.
//!
//! Una sola vez en `release`: si el valor ya es el final, no hace nada.

use crate::{PaintedControl, Settings, SettingsAction};

/// Aplica el valor final por el mismo camino de hoy, una sola vez.
pub(crate) fn apply_switch_on(
    settings: &mut Settings,
    control: PaintedControl,
    on: bool,
) -> SettingsAction {
    match control {
        PaintedControl::DockSwitch(card) => {
            let mut preferences = settings.preferences();
            match card {
                0 => preferences.dock.magnification = on,
                1 => preferences.dock.auto_hide = on,
                2 => preferences.dock.animate_launch = on,
                3 => preferences.dock.show_indicators = on,
                _ => preferences.dock.previews = on,
            }
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        PaintedControl::MenubarSwitch(row) => {
            let order = settings.preferences().menubar.order;
            let Some(item) = order.get(row.min(7)).copied() else {
                return SettingsAction::Stay;
            };
            let mut preferences = settings.preferences();
            let current = crate::logic::menubar_on(&preferences.menubar, item);
            if current == on {
                return SettingsAction::Stay;
            }
            crate::logic::toggle_menubar(&mut preferences.menubar, item);
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        PaintedControl::BatteryReceivers => {
            let mut preferences = settings.preferences();
            preferences.menubar.battery_receivers = on;
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        PaintedControl::BatteryEnergy => {
            let mut preferences = settings.preferences();
            preferences.menubar.battery_energy = on;
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        PaintedControl::VolumeApps => {
            let mut preferences = settings.preferences();
            preferences.menubar.volume_apps = on;
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        PaintedControl::TaskbarSwitch => {
            settings.values_mut().taskbar_auto = on;
            SettingsAction::TaskbarAuto(on)
        }
        PaintedControl::DateTimeSwitch => {
            let mut preferences = settings.preferences();
            preferences.general.hour_24 = on;
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        PaintedControl::DateTimeAutoTime => SettingsAction::DateTimeAutoTime(on),
        PaintedControl::DateTimeAutoZone => SettingsAction::DateTimeAutoZone(on),
        PaintedControl::UpdateSwitch(index) => {
            let mut preferences = settings.preferences();
            if index == 0 {
                preferences.updates.automatic = on;
            } else {
                preferences.updates.test_versions = on;
            }
            settings.values_mut().preferences = preferences;
            SettingsAction::Changed(preferences)
        }
        _ => SettingsAction::Stay,
    }
}
