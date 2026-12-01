//! Pie de la ventana: aviso a la izquierda y botones a la derecha.

use dokka_scene::{Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use super::super::UpdateWindow;
use super::super::state::UpdateControl;
use super::super::texts::{hint, primary_label, secondary_label};
use super::chrome::{ButtonStyle, button};

/// Aviso pequeño a la izquierda del pie, vacío cuando no hay.
fn hint_text(theme: &Theme, hint: &str, center_y: f32) -> Option<Text> {
    if hint.is_empty() {
        return None;
    }
    Some(Text {
        x: measures::FOOTER_MARGIN + 8.0,
        center_y,
        content: hint.to_owned(),
        size: measures::HINT_SIZE,
        is_bold: false,
        color: theme.updates.secondary,
        align: TextAlign::Left,
    })
}

/// Pie común: aviso a la izquierda y botones a la derecha. El botón único es
/// gris al descargar ("Cancelar") y azul en el resto ("Listo", "Reintentar").
pub(super) fn footer(theme: &Theme, window: &UpdateWindow, scene: &mut dokka_scene::Scene) {
    let height = window.layout_height();
    let (_, button_y, _, button_h) = measures::primary_rect(height);
    let middle = button_y + button_h / 2.0;
    if let Some(note) = hint_text(theme, hint(window.status()), middle) {
        scene.texts.push(note);
    }
    let primary = primary_label(window.status());
    let secondary = secondary_label(window.status());
    if let (Some(first), Some(second)) = (secondary, primary) {
        let (panel, text) = button(
            theme,
            window,
            UpdateControl::Secondary,
            measures::secondary_rect(height),
            first,
            ButtonStyle::Muted,
        );
        scene.flat_panels.push(panel);
        scene.texts.push(text);
        let (panel, text) = button(
            theme,
            window,
            UpdateControl::Primary,
            measures::primary_rect(height),
            second,
            ButtonStyle::Accent,
        );
        scene.flat_panels.push(panel);
        scene.texts.push(text);
    } else if let Some(label) = primary {
        let style = match window.status() {
            dokka_model::UpdateStatus::Downloading { .. } => ButtonStyle::Muted,
            _ => ButtonStyle::Accent,
        };
        let (panel, text) = button(
            theme,
            window,
            UpdateControl::Primary,
            measures::primary_rect(height),
            label,
            style,
        );
        scene.flat_panels.push(panel);
        scene.texts.push(text);
    }
}
