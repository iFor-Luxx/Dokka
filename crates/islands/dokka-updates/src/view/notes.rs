//! Novedades de la tarjeta: una línea por novedad, recortada con "…".

use dokka_model::NoteLine;
use dokka_scene::{Color, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use super::super::texts::{test_warning, truncate};

/// Textos visibles de las novedades con el desplazamiento aplicado.
pub(super) fn note_texts(
    theme: &Theme,
    notes: &[NoteLine],
    is_test: bool,
    scroll: f32,
) -> Vec<Text> {
    let mut texts = Vec::new();
    let left = measures::CARD_LEFT + measures::CARD_PAD_X;
    let top = measures::CARD_TOP + measures::CARD_PAD_Y;
    let bottom = measures::CARD_TOP + measures::card_height() - measures::CARD_PAD_Y;
    let mut y = top - scroll;
    let mut started = false;
    for note in notes {
        match note {
            NoteLine::Heading(line) => {
                if started {
                    y += measures::NOTES_SECTION_GAP;
                }
                push_if_visible(
                    &mut texts,
                    left,
                    y,
                    bottom,
                    &truncate(line, measures::NOTES_HEADING_MAX),
                    measures::NOTES_HEADING_SIZE,
                    true,
                    theme.updates.text,
                );
                y += measures::NOTES_LINE + measures::NOTES_TITLE_GAP;
                started = true;
            }
            NoteLine::Text(line) => {
                push_if_visible(
                    &mut texts,
                    left,
                    y,
                    bottom,
                    &truncate(line, measures::NOTES_BODY_MAX),
                    measures::NOTES_BODY_SIZE,
                    false,
                    theme.updates.text,
                );
                y += measures::NOTES_LINE;
            }
            NoteLine::Item(line) => {
                push_if_visible(
                    &mut texts,
                    left,
                    y,
                    bottom,
                    &truncate(&format!("• {line}"), measures::NOTES_ITEM_MAX),
                    measures::NOTES_BODY_SIZE,
                    false,
                    theme.updates.text,
                );
                y += measures::NOTES_LINE;
            }
        }
    }
    if is_test {
        y += measures::NOTES_SECTION_GAP;
        push_if_visible(
            &mut texts,
            left,
            y,
            bottom,
            &truncate(test_warning(), measures::NOTES_BODY_MAX),
            measures::HINT_SIZE,
            false,
            theme.updates.secondary,
        );
    }
    texts
}

/// Añade la línea solo si su centro cae dentro de la tarjeta.
#[allow(clippy::too_many_arguments)] // Son los campos sueltos de un texto.
fn push_if_visible(
    texts: &mut Vec<Text>,
    x: f32,
    top: f32,
    bottom: f32,
    content: &str,
    size: f32,
    is_bold: bool,
    color: Color,
) {
    let center_y = top + measures::NOTES_LINE / 2.0;
    if center_y < measures::CARD_TOP + measures::CARD_PAD_Y
        || center_y > bottom + measures::NOTES_LINE / 2.0
    {
        return;
    }
    texts.push(Text {
        x,
        center_y,
        content: content.to_owned(),
        size,
        is_bold,
        color,
        align: TextAlign::Left,
    });
}
