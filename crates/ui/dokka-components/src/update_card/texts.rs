//! Textos de la tarjeta: título con la versión, subtítulo y botón.
//! Vive aparte para que `view.rs` no crezca.

use dokka_scene::{Rect, Text, TextAlign};
use dokka_theme::{Theme, update_card as measures};

use super::layout::texts_rect;
use super::props::UpdateCardProps;

/// Título ("Dokka X disponible"), subtítulo y etiqueta del botón.
pub(crate) fn panel_texts(theme: &Theme, bounds: Rect, props: &UpdateCardProps) -> Vec<Text> {
    let texts = texts_rect(bounds);
    vec![
        Text {
            x: texts.x,
            center_y: texts.y + texts.height / 2.0 - 11.0,
            content: title(props),
            size: measures::TITLE_SIZE,
            is_bold: true,
            color: theme.tray.text,
            align: TextAlign::Left,
        },
        Text {
            x: texts.x,
            center_y: texts.y + texts.height / 2.0 + 11.0,
            content: subtitle(props),
            size: measures::SUBTITLE_SIZE,
            is_bold: false,
            color: theme.tray.secondary,
            align: TextAlign::Left,
        },
        Text {
            x: bounds.x + bounds.width - measures::PADDING - measures::BUTTON_WIDTH / 2.0,
            center_y: bounds.y + bounds.height / 2.0,
            content: measures::VIEW_LABEL.to_owned(),
            size: measures::BUTTON_TEXT_SIZE,
            is_bold: true,
            color: theme.tray.text,
            align: TextAlign::Center,
        },
    ]
}

/// "Dokka 0.0.3 disponible" con la versión avisada.
fn title(props: &UpdateCardProps) -> String {
    format!("Dokka {} disponible", props.version)
}

fn subtitle(props: &UpdateCardProps) -> String {
    if props.is_test {
        measures::TEST_SUBTITLE.to_owned()
    } else {
        measures::STABLE_SUBTITLE.to_owned()
    }
}
