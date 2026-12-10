//! Piezas comunes: semáforos, azulejo, botones y barra.

use dokka_scene::{Icon, IconImage, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use super::super::UpdateWindow;
use super::super::state::UpdateControl;

/// Fondo común: ventana blanca con borde fino y sombra suave.
pub(super) fn base_scene(theme: &Theme) -> dokka_scene::Scene {
    dokka_scene::Scene {
        panel: Panel {
            bounds: Rect {
                x: 0.0,
                y: 0.0,
                width: measures::WIDTH,
                height: measures::HEIGHT,
            },
            corner_radius: measures::CORNER_RADIUS,
            border_width: measures::BORDER_WIDTH,
            tint: theme.updates.window,
            border: theme.updates.window_border,
        },
        panel_shadow: Some(dokka_scene::Shadow {
            color: theme.tray.shadow,
            blur: measures::SHADOW_BLUR,
            offset: (0.0, measures::SHADOW_OFFSET_Y),
        }),
        panels: Vec::new(),
        flat_panels: Vec::new(),
        lifted: Vec::new(),
        clipped: None,
        highlight: None,
        dividers: Vec::new(),
        cursors: Vec::new(),
        icons: Vec::new(),
        dots: Vec::new(),
        texts: Vec::new(),
        thumbnails: Vec::new(),
        labels: Vec::new(),
        opacity: 1.0,
        scale: 1.0,
        blur: 0.0,
        header_veil: None,
        overlay: None,
        submenu: None,
        menu_drop: None,
    }
}

/// Los tres semáforos: solo el rojo responde y muestra su X al pasar.
pub(super) fn traffic(theme: &Theme, window: &UpdateWindow) -> Vec<Icon> {
    let hovered = window.hovered() == Some(UpdateControl::TrafficClose);
    let red = if hovered {
        dokka_icons::traffic_close_dot(theme.updates.traffic_close, theme.updates.traffic_symbol)
    } else {
        dokka_icons::traffic_dot(theme.updates.traffic_close)
    };
    let idle = dokka_icons::traffic_dot(theme.updates.traffic_idle);
    [
        (red, theme.updates.traffic_close),
        (idle.clone(), theme.updates.traffic_idle),
        (idle, theme.updates.traffic_idle),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (drawing, placeholder))| Icon {
        x: measures::TRAFFIC_LEFT + index as f32 * measures::TRAFFIC_PITCH,
        y: measures::TRAFFIC_TOP,
        side: measures::TRAFFIC_DIAMETER,
        image: Some(IconImage::Drawing(std::sync::Arc::new(drawing))),
        placeholder,
        placeholder_radius: 0.0,
    })
    .collect()
}

/// Marca de la app a su lado y posición.
// TODO: el tile debería ser el rojo de marca (#FF1E26), aún no existe en dokka-theme.
pub(super) fn app_icon(theme: &Theme, x: f32, y: f32, side: f32, radius: f32) -> Icon {
    Icon {
        x,
        y,
        side,
        image: Some(IconImage::Drawing(std::sync::Arc::new(
            dokka_icons::dokka_mark(theme.updates.app, theme.updates.app_ink),
        ))),
        placeholder: theme.updates.app,
        placeholder_radius: radius,
    }
}

/// Cómo va el botón: azul principal o gris secundario.
#[derive(Clone, Copy)]
pub(super) enum ButtonStyle {
    Accent,
    Muted,
}

/// Botón píldora del pie con su etiqueta y respuesta al pasar y pulsar.
pub(super) fn button(
    theme: &Theme,
    window: &UpdateWindow,
    control: UpdateControl,
    rect: (f32, f32, f32, f32),
    label: &str,
    style: ButtonStyle,
) -> (Panel, Text) {
    let hovered = window.hovered() == Some(control);
    let pressed = window.pressed() == Some(control);
    let tint = match style {
        ButtonStyle::Accent => {
            if pressed {
                theme.updates.accent_pressed
            } else if hovered {
                theme.updates.accent_hover
            } else {
                theme.updates.accent
            }
        }
        ButtonStyle::Muted => {
            if pressed {
                theme.updates.muted_pressed
            } else if hovered {
                theme.updates.muted_hover
            } else {
                theme.updates.muted
            }
        }
    };
    let (text_color, border) = match style {
        ButtonStyle::Accent => (theme.menu.highlighted_text, tint),
        ButtonStyle::Muted => (theme.updates.text, tint),
    };
    let panel = Panel {
        bounds: Rect {
            x: rect.0,
            y: rect.1,
            width: rect.2,
            height: rect.3,
        },
        corner_radius: measures::BUTTON_RADIUS,
        border_width: 0.0,
        tint,
        border,
    };
    let text = Text {
        x: rect.0 + rect.2 / 2.0,
        center_y: rect.1 + rect.3 / 2.0,
        content: label.to_owned(),
        size: measures::BUTTON_TEXT_SIZE,
        is_bold: true,
        color: text_color,
        align: TextAlign::Center,
    };
    (panel, text)
}

/// Barra de avance: pista gris y relleno azul según la fracción.
pub(super) fn bar_panels(theme: &Theme, top: f32, fraction: f32) -> [Panel; 2] {
    let x = (measures::WIDTH - measures::BAR_WIDTH) / 2.0;
    let track = Panel {
        bounds: Rect {
            x,
            y: top,
            width: measures::BAR_WIDTH,
            height: measures::BAR_HEIGHT,
        },
        corner_radius: measures::BAR_RADIUS,
        border_width: 0.0,
        tint: theme.updates.bar_track,
        border: theme.updates.bar_track,
    };
    let full = (measures::BAR_WIDTH * fraction).clamp(0.0, measures::BAR_WIDTH);
    // Al menos un círculo: el radio nunca supera el ancho.
    let full = if full > 0.0 {
        full.clamp(measures::BAR_HEIGHT, measures::BAR_WIDTH)
    } else {
        0.0
    };
    let fill = Panel {
        bounds: Rect {
            x,
            y: top,
            width: full,
            height: measures::BAR_HEIGHT,
        },
        corner_radius: measures::BAR_RADIUS,
        border_width: 0.0,
        tint: theme.updates.accent,
        border: theme.updates.accent,
    };
    [track, fill]
}
