//! Dónde está cada interruptor y cómo está: golpe y toque.
//!
//! Usa la misma geometría que el dibujo para que el pulsar, el arrastre y la
//! animación caigan donde se ve cada control.

use dokka_components::switch::switch_touch;
use dokka_scene::Rect;
use dokka_theme::settings as measures;

use crate::logic::{
    SECTION_DOCK, SECTION_MENUBAR, SECTION_TASKBAR, battery_top, card_heights, card_tops,
    content_row, edit_card_tops, menubar_top, update_layout,
};
use crate::{PaintedControl, Settings};

/// Control interruptor bajo el punto, si hay alguno.
pub(crate) fn switch_control_at(settings: &Settings, x: f32, y: f32) -> Option<PaintedControl> {
    let selected = settings.selected();
    let width = settings.content_width();
    let general = settings.general();
    let scroll = settings.scroll_offset();
    if let Some(switch) = crate::logic::dock_switch_at(selected, width, x, y) {
        use crate::logic::DockSwitch as Hit;
        let card = match switch {
            Hit::Magnification => 0,
            Hit::AutoHide => 1,
            Hit::AnimateLaunch => 2,
            Hit::ShowIndicators => 3,
            Hit::Previews => 4,
        };
        return Some(PaintedControl::DockSwitch(card));
    }
    if let Some(row) = crate::logic::menubar_switch_at(selected, width, x, y) {
        return Some(PaintedControl::MenubarSwitch(row));
    }
    if crate::logic::battery_switch_at(selected, width, x, y).is_some() {
        return Some(PaintedControl::BatteryReceivers);
    }
    if crate::logic::battery_energy_switch_at(selected, width, x, y).is_some() {
        return Some(PaintedControl::BatteryEnergy);
    }
    if crate::logic::volume_apps_switch_at(selected, width, x, y).is_some() {
        return Some(PaintedControl::VolumeApps);
    }
    if crate::logic::taskbar_switch_at(selected, width, x, y).is_some() {
        return Some(PaintedControl::TaskbarSwitch);
    }
    if general == crate::general::GeneralPage::DateTime {
        let edit = settings.datetime_edit();
        let can_change = edit.can_change;
        if crate::logic::hour24_at(edit, width, scroll, x, y) {
            return Some(PaintedControl::DateTimeSwitch);
        }
        if can_change && crate::logic::auto_time_at(edit, width, scroll, x, y) {
            return Some(PaintedControl::DateTimeAutoTime);
        }
        if can_change && crate::logic::auto_zone_at(edit, width, scroll, x, y) {
            return Some(PaintedControl::DateTimeAutoZone);
        }
    }
    if let Some(index) = crate::logic::update_switch_at(general, width, scroll, x, y) {
        return Some(PaintedControl::UpdateSwitch(index));
    }
    None
}

/// Cómo está el interruptor, si es uno.
pub(crate) fn switch_is_on(settings: &Settings, control: PaintedControl) -> Option<bool> {
    let preferences = settings.preferences();
    match control {
        PaintedControl::DockSwitch(card) => match card {
            0 => Some(preferences.dock.magnification),
            1 => Some(preferences.dock.auto_hide),
            2 => Some(preferences.dock.animate_launch),
            3 => Some(preferences.dock.show_indicators),
            _ => Some(preferences.dock.previews),
        },
        PaintedControl::MenubarSwitch(row) => {
            let order = preferences.menubar.order;
            let item = order.get(row.min(7)).copied()?;
            Some(crate::logic::menubar_on(&preferences.menubar, item))
        }
        PaintedControl::BatteryReceivers => Some(preferences.menubar.battery_receivers),
        PaintedControl::BatteryEnergy => Some(preferences.menubar.battery_energy),
        PaintedControl::VolumeApps => Some(preferences.menubar.volume_apps),
        PaintedControl::TaskbarSwitch => Some(settings.taskbar_auto()),
        PaintedControl::DateTimeSwitch => Some(preferences.general.hour_24),
        PaintedControl::DateTimeAutoTime => Some(
            settings
                .system_summary()
                .map(|summary| summary.datetime.auto_time)
                == Some(Some(true)),
        ),
        PaintedControl::DateTimeAutoZone => Some(
            settings
                .system_summary()
                .map(|summary| summary.datetime.auto_timezone)
                == Some(Some(true)),
        ),
        PaintedControl::UpdateSwitch(index) => {
            if index == 0 {
                Some(preferences.updates.automatic)
            } else {
                Some(preferences.updates.test_versions)
            }
        }
        _ => None,
    }
}

/// Zona de toque del interruptor en coordenadas de contenido.
pub(crate) fn switch_touch_for(settings: &Settings, control: PaintedControl) -> Option<Rect> {
    let width = settings.content_width();
    let scroll = settings.scroll_offset();
    match control {
        PaintedControl::DockSwitch(card) => {
            let tops = card_tops(SECTION_DOCK);
            let (top, heights, index) = match card {
                0 => (tops.first().copied()?, card_heights(SECTION_DOCK, 0), 1),
                1 => (tops.get(1).copied()?, card_heights(SECTION_DOCK, 1), 1),
                2 => (tops.get(2).copied()?, card_heights(SECTION_DOCK, 2), 0),
                3 => (tops.get(2).copied()?, card_heights(SECTION_DOCK, 2), 1),
                _ => (tops.get(2).copied()?, card_heights(SECTION_DOCK, 2), 2),
            };
            Some(switch_touch(content_row(top, &heights, index, width)))
        }
        PaintedControl::MenubarSwitch(row) => {
            let top = menubar_top()?;
            let heights = card_heights(SECTION_MENUBAR, 0);
            Some(switch_touch(content_row(top, &heights, row.min(7), width)))
        }
        PaintedControl::BatteryReceivers
        | PaintedControl::BatteryEnergy
        | PaintedControl::VolumeApps => {
            let top = battery_top()?;
            let heights = card_heights(SECTION_MENUBAR, 1);
            let index = if control == PaintedControl::BatteryReceivers {
                2
            } else if control == PaintedControl::BatteryEnergy {
                3
            } else {
                4
            };
            Some(switch_touch(content_row(top, &heights, index, width)))
        }
        PaintedControl::TaskbarSwitch => {
            let tops = card_tops(SECTION_TASKBAR);
            let top = tops.into_iter().next()?;
            let heights = card_heights(SECTION_TASKBAR, 0);
            Some(switch_touch(content_row(top, &heights, 0, width)))
        }
        PaintedControl::DateTimeSwitch
        | PaintedControl::DateTimeAutoTime
        | PaintedControl::DateTimeAutoZone => {
            let edit = settings.datetime_edit();
            let tops = edit_card_tops(edit, scroll);
            let (card, index, rows) = match control {
                PaintedControl::DateTimeAutoTime => {
                    let rows = if edit.server_editing { 3 } else { 2 };
                    (0, 0, rows)
                }
                PaintedControl::DateTimeAutoZone => {
                    let rows = 2 + edit.zones.len().min(crate::datetime_edit::visible_zones());
                    (2, 0, rows)
                }
                _ => {
                    let rows = if edit.manual_editing { 4 } else { 2 };
                    let index = if edit.manual_editing { 3 } else { 1 };
                    (1, index, rows)
                }
            };
            let heights = vec![measures::CONTENT_ROW_HEIGHT; rows];
            let top = tops.get(card).copied()?;
            Some(switch_touch(content_row(top, &heights, index, width)))
        }
        PaintedControl::UpdateSwitch(index) => {
            let layout = update_layout(scroll);
            let heights = [
                measures::UPDATE_SWITCH_ROW_HEIGHT,
                measures::UPDATE_SWITCH_ROW_HEIGHT,
            ];
            Some(switch_touch(content_row(
                layout.switches,
                &heights,
                index.min(1),
                width,
            )))
        }
        _ => None,
    }
}
