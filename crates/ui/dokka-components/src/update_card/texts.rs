//! Textos de la tarjeta: título con la versión, descripción en dos
//! líneas y etiquetas de los botones. Vive aparte para que `view.rs`
//! no crezca.

use dokka_scene::{Rect, Text, TextAlign};
use dokka_theme::{Theme, update_card as measures};

use super::layout::{install_rect, later_rect, title_center_y};
use super::props::UpdateCardProps;

/// Título, dos líneas de texto y etiquetas de los botones.
pub(crate) fn panel_texts(theme: &Theme, bounds: Rect, props: &UpdateCardProps) -> Vec<Text> {
    let (texts_x, _) = super::layout::texts_origin(bounds);
    let title_y = title_center_y(bounds);
    let first_y = title_y + measures::TITLE_TO_BODY_FIRST;
    let second_y = first_y + measures::BODY_LINE_STEP;
    let later = later_rect(bounds);
    let install = install_rect(bounds);
    vec![
        Text {
            x: texts_x,
            center_y: title_y,
            content: title(props),
            size: measures::TITLE_SIZE,
            is_bold: true,
            color: theme.tray.text,
            align: TextAlign::Left,
        },
        Text {
            x: texts_x,
            center_y: first_y,
            content: body_first(props).to_owned(),
            size: measures::BODY_SIZE,
            is_bold: false,
            color: theme.tray.text,
            align: TextAlign::Left,
        },
        Text {
            x: texts_x,
            center_y: second_y,
            content: body_second(props).to_owned(),
            size: measures::BODY_SIZE,
            is_bold: false,
            color: theme.tray.text,
            align: TextAlign::Left,
        },
        Text {
            x: later.x + later.width / 2.0,
            center_y: later.y + later.height / 2.0,
            content: measures::LATER_LABEL.to_owned(),
            size: measures::BUTTON_TEXT_SIZE,
            is_bold: false,
            color: theme.tray.text,
            align: TextAlign::Center,
        },
        Text {
            x: install.x + install.width / 2.0,
            center_y: install.y + install.height / 2.0,
            content: primary_label(props).to_owned(),
            size: measures::BUTTON_TEXT_SIZE,
            is_bold: true,
            color: theme.updates.app_ink,
            align: TextAlign::Center,
        },
    ]
}

/// "Actualizar a Dokka X" o "Probar Dokka X" con la versión avisada.
fn title(props: &UpdateCardProps) -> String {
    if props.is_test {
        format!("{}{}", measures::TEST_TITLE_PREFIX, props.version)
    } else {
        format!("{}{}", measures::STABLE_TITLE_PREFIX, props.version)
    }
}

fn body_first(props: &UpdateCardProps) -> &'static str {
    if props.is_test {
        measures::TEST_BODY_FIRST
    } else {
        measures::STABLE_BODY_FIRST
    }
}

fn body_second(props: &UpdateCardProps) -> &'static str {
    if props.is_test {
        measures::TEST_BODY_SECOND
    } else {
        measures::STABLE_BODY_SECOND
    }
}

/// "Instalar" con versión estable y "Probar" con versión de prueba.
fn primary_label(props: &UpdateCardProps) -> &'static str {
    if props.is_test {
        measures::TRY_LABEL
    } else {
        measures::INSTALL_LABEL
    }
}
