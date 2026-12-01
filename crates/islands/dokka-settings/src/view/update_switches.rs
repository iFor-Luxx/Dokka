//! Filas de hábitos y búsqueda en "Actualización de Dokka".
//!
//! La tarjeta de hábitos trae "Buscar automáticamente" y "Recibir versiones
//! de prueba" con su nota en dos líneas y su interruptor; la tarjeta de
//! búsqueda trae la fila "Buscar ahora" con su texto centrado.

use dokka_components::settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_scene::{Divider, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

use super::super::logic::UpdateLayout;
use super::super::painted::PaintedControl;
use super::super::state::Settings;
use super::content::switch_pieces;
use super::general_rows::hidden_panel;

/// Tarjeta de hábitos con sus dos filas.
pub(crate) fn switches_card(
    theme: &Theme,
    width: f32,
    window_height: f32,
    layout: &UpdateLayout,
) -> (Panel, Vec<Divider>) {
    let heights = vec![
        measures::UPDATE_SWITCH_ROW_HEIGHT,
        measures::UPDATE_SWITCH_ROW_HEIGHT,
    ];
    let props = SettingsGroupProps {
        top: layout.switches,
        rows: vec![String::new(), String::new()],
        heights,
        width,
    };
    let height = 2.0 * measures::UPDATE_SWITCH_ROW_HEIGHT;
    if layout.switches + height < measures::CONTENT_TOP || layout.switches > window_height {
        return (hidden_panel(theme), Vec::new());
    }
    (group_panel(theme, &props), group_dividers(theme, &props))
}

/// Títulos con sus notas a la izquierda de cada fila de hábitos.
pub(crate) fn switch_texts_at(
    theme: &Theme,
    window_height: f32,
    layout: &UpdateLayout,
) -> Vec<Text> {
    let rows = [
        ("Buscar automáticamente", "Al abrir Dokka y una vez al día"),
        (
            "Recibir versiones de prueba",
            "Llegan antes y pueden fallar",
        ),
    ];
    let mut texts = Vec::new();
    for (index, (title, note)) in rows.into_iter().enumerate() {
        let top = layout.switches + index as f32 * measures::UPDATE_SWITCH_ROW_HEIGHT;
        let middle = top + measures::UPDATE_SWITCH_ROW_HEIGHT / 2.0;
        if middle < measures::CONTENT_TOP || middle > window_height {
            continue;
        }
        let left = measures::CONTENT_LEFT + measures::CONTENT_PADDING;
        texts.push(Text {
            x: left,
            center_y: middle - measures::UPDATE_LINE_OFFSET,
            content: title.to_owned(),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: theme.settings.row_text,
            align: TextAlign::Left,
        });
        texts.push(Text {
            x: left,
            center_y: middle + measures::UPDATE_LINE_OFFSET,
            content: note.to_owned(),
            size: measures::UPDATE_NOTE_SIZE,
            is_bold: false,
            color: theme.settings.card_text,
            align: TextAlign::Left,
        });
    }
    texts
}

/// Interruptores de ambas filas de hábitos.
pub(crate) fn switches_at(
    theme: &Theme,
    settings: &Settings,
    width: f32,
    layout: &UpdateLayout,
) -> Vec<Panel> {
    let heights = [
        measures::UPDATE_SWITCH_ROW_HEIGHT,
        measures::UPDATE_SWITCH_ROW_HEIGHT,
    ];
    let mut panels = Vec::new();
    for (index, on) in [
        settings.preferences().updates.automatic,
        settings.preferences().updates.test_versions,
    ]
    .into_iter()
    .enumerate()
    {
        panels.extend(switch_pieces(
            theme,
            layout.switches,
            &heights,
            index,
            on,
            width,
        ));
    }
    panels
}

/// Fila "Buscar ahora" con su texto centrado.
pub(crate) fn check_pieces(
    theme: &Theme,
    width: f32,
    window_height: f32,
    layout: &UpdateLayout,
) -> (Panel, Option<Text>) {
    let hidden = hidden_panel(theme);
    if layout.check + measures::UPDATE_CHECK_ROW_HEIGHT < measures::CONTENT_TOP
        || layout.check > window_height
    {
        return (hidden, None);
    }
    let props = SettingsGroupProps {
        top: layout.check,
        rows: vec![String::new()],
        heights: vec![measures::UPDATE_CHECK_ROW_HEIGHT],
        width,
    };
    let panel = group_panel(theme, &props);
    let middle = layout.check + measures::UPDATE_CHECK_ROW_HEIGHT / 2.0;
    let text = Text {
        x: measures::CONTENT_LEFT + width / 2.0,
        center_y: middle,
        content: measures::UPDATE_CHECK_LABEL.to_owned(),
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: false,
        color: theme.settings.row_text,
        align: TextAlign::Center,
    };
    (panel, Some(text))
}

/// Resaltado de la fila "Buscar ahora" bajo el cursor.
pub(crate) fn check_hover(
    theme: &Theme,
    settings: &Settings,
    width: f32,
    layout: &UpdateLayout,
) -> Panel {
    let hidden = Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
        border_width: 0.0,
        tint: theme.settings.hover,
        border: theme.settings.hover,
    };
    if settings.values().control != Some(PaintedControl::UpdateCheck) {
        return hidden;
    }
    Panel {
        bounds: Rect {
            x: measures::CONTENT_LEFT,
            y: layout.check,
            width,
            height: measures::UPDATE_CHECK_ROW_HEIGHT,
        },
        corner_radius: measures::REORDER_HIGHLIGHT_RADIUS,
        border_width: 0.0,
        tint: theme.settings.hover,
        border: theme.settings.hover,
    }
}
