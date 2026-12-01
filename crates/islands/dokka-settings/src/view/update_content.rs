//! Apartado "Actualización de Dokka": estado, hábitos, búsqueda y desinstalar.
//!
//! Arriba la tarjeta de estado con "Dokka X" y su situación ("Hay una
//! versión nueva: Y" con la píldora "Ver", "Buscando…", "Al día", "No se
//! pudo buscar" o el progreso); luego la tarjeta de hábitos con
//! "Buscar automáticamente" (nota "Al abrir Dokka y una vez al día") y
//! "Recibir versiones de prueba" (nota "Llegan antes y pueden fallar");
//! luego la fila "Buscar ahora" con su nota y, separada abajo, la fila de
//! desinstalar en rojo (atenuada sin instalar, con su nota). Con scroll.

use dokka_components::settings_group::{SettingsGroupProps, group_dividers, group_panel};
use dokka_scene::{Divider, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, settings as measures};

use super::super::logic::{
    has_update, update_layout, update_status_line, update_title, update_view_rect,
};
use super::super::painted::PaintedControl;
use super::super::state::Settings;
use super::about_cards::section_header;
use super::content::ContentScene;
use super::general_rows::{hide_above, hidden_icon, hidden_panel};
use super::uninstall_button::uninstall_pieces;
use super::update_switches::{
    check_hover, check_pieces, switch_texts_at, switches_card, switches_at,
};

/// Ficha completa del apartado.
pub(crate) fn update_content(theme: &Theme, settings: &Settings) -> ContentScene {
    let width = settings.content_width();
    let scroll = settings.scroll_offset();
    let window_height = settings.window_height();
    let layout = update_layout(scroll);
    let mut flats = Vec::new();
    let mut dividers = Vec::new();
    let mut icons = Vec::new();
    let mut texts = Vec::new();

    let (panel, card_dividers) = status_card(theme, width, window_height, &layout);
    flats.push(panel);
    dividers.extend(hide_above(card_dividers, window_height));
    texts.extend(status_texts(theme, settings, window_height, &layout));
    let (view_panel, view_text) = view_pieces(theme, settings, width, window_height);
    flats.push(view_panel);
    if let Some(text) = view_text {
        texts.push(text);
    }

    let (panel, card_dividers) = switches_card(theme, width, window_height, &layout);
    flats.push(panel);
    dividers.extend(hide_above(card_dividers, window_height));
    texts.extend(switch_texts_at(theme, window_height, &layout));
    flats.extend(switches_at(theme, settings, width, &layout));

    let (panel, check_text) = check_pieces(theme, width, window_height, &layout);
    flats.push(panel);
    if let Some(text) = check_text {
        texts.push(text);
    }
    texts.extend(section_header(
        theme,
        layout.footnote,
        measures::UPDATE_FOOTNOTE,
        width,
        window_height,
    ));

    flats.push(update_hover(theme, settings, width));
    flats.push(check_hover(theme, settings, width, &layout));
    icons.push(hidden_icon(theme));
    icons.push(hidden_icon(theme));

    let uninstall = uninstall_pieces(theme, settings, width, window_height, scroll);
    flats.extend(uninstall.flats);
    icons.extend(uninstall.icons);
    texts.extend(uninstall.texts);
    ContentScene {
        flats,
        dividers,
        icons,
        texts,
    }
}

/// Tarjeta de estado con "Dokka X" y su situación.
fn status_card(
    theme: &Theme,
    width: f32,
    window_height: f32,
    layout: &super::super::logic::UpdateLayout,
) -> (Panel, Vec<Divider>) {
    let props = SettingsGroupProps {
        top: layout.status,
        rows: vec![String::new()],
        heights: vec![measures::UPDATE_STATUS_ROW_HEIGHT],
        width,
    };
    if layout.status + measures::UPDATE_STATUS_ROW_HEIGHT < measures::CONTENT_TOP
        || layout.status > window_height
    {
        return (hidden_panel(theme), Vec::new());
    }
    (group_panel(theme, &props), group_dividers(theme, &props))
}

/// Título y situación a la izquierda de la tarjeta de estado.
fn status_texts(
    theme: &Theme,
    settings: &Settings,
    window_height: f32,
    layout: &super::super::logic::UpdateLayout,
) -> Vec<Text> {
    let middle = layout.status + measures::UPDATE_STATUS_ROW_HEIGHT / 2.0;
    let title_y = middle - measures::UPDATE_LINE_OFFSET;
    let note_y = middle + measures::UPDATE_LINE_OFFSET;
    if middle < measures::CONTENT_TOP || middle > window_height {
        return Vec::new();
    }
    let left = measures::CONTENT_LEFT + measures::CONTENT_PADDING;
    vec![
        Text {
            x: left,
            center_y: title_y,
            content: update_title(settings.dokka_version()),
            size: measures::CONTENT_LABEL_SIZE,
            is_bold: false,
            color: theme.settings.row_text,
            align: TextAlign::Left,
        },
        Text {
            x: left,
            center_y: note_y,
            content: update_status_line(settings.update_status()),
            size: measures::UPDATE_NOTE_SIZE,
            is_bold: false,
            color: theme.settings.card_text,
            align: TextAlign::Left,
        },
    ]
}

/// Píldora "Ver" a la derecha de la tarjeta de estado, solo con versión nueva.
fn view_pieces(
    theme: &Theme,
    settings: &Settings,
    width: f32,
    window_height: f32,
) -> (Panel, Option<Text>) {
    let hidden = Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        corner_radius: measures::UPDATE_VIEW_RADIUS,
        border_width: 0.0,
        tint: theme.settings.switch_on,
        border: theme.settings.switch_on,
    };
    if !has_update(settings.update_status()) {
        return (hidden, None);
    }
    let bounds = update_view_rect(settings.scroll_offset(), width);
    let middle = bounds.y + bounds.height / 2.0;
    if bounds.y + bounds.height < measures::CONTENT_TOP || bounds.y > window_height {
        return (hidden, None);
    }
    let panel = Panel {
        bounds,
        corner_radius: measures::UPDATE_VIEW_RADIUS,
        border_width: 0.0,
        tint: theme.settings.switch_on,
        border: theme.settings.switch_on,
    };
    let text = Text {
        x: bounds.x + bounds.width / 2.0,
        center_y: middle,
        content: measures::UPDATE_VIEW_LABEL.to_owned(),
        size: measures::CONTENT_LABEL_SIZE,
        is_bold: false,
        color: theme.settings.switch_knob,
        align: TextAlign::Center,
    };
    (panel, Some(text))
}

/// Resaltado de la píldora "Ver" bajo el cursor, solo con versión nueva.
fn update_hover(theme: &Theme, settings: &Settings, width: f32) -> Panel {
    let hidden = Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        corner_radius: measures::UPDATE_VIEW_RADIUS,
        border_width: 0.0,
        tint: theme.settings.hover,
        border: theme.settings.hover,
    };
    if settings.values().control != Some(PaintedControl::UpdateView) {
        return hidden;
    }
    if !has_update(settings.update_status()) {
        return hidden;
    }
    let bounds = update_view_rect(settings.scroll_offset(), width);
    Panel {
        bounds,
        corner_radius: measures::UPDATE_VIEW_RADIUS,
        border_width: 0.0,
        tint: theme.settings.hover,
        border: theme.settings.hover,
    }
}

/// Resaltado de la fila "Buscar ahora" bajo el cursor.
fn check_hover(
    theme: &Theme,
    settings: &Settings,
    width: f32,
    layout: &super::super::logic::UpdateLayout,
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
