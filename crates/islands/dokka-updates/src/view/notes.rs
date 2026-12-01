//! Novedades de la tarjeta: todo el texto, partido en líneas que caben.

use dokka_model::NoteLine;
use dokka_scene::{Color, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use super::super::texts::{test_warning, truncate};
use super::super::wrap_notes::note_rows;

/// Marca de cada punto de la lista.
const BULLET: &str = "•";

/// Textos visibles de las novedades con el desplazamiento aplicado.
pub(super) fn note_texts(
    theme: &Theme,
    notes: &[NoteLine],
    is_test: bool,
    scroll: f32,
    height: f32,
) -> Vec<Text> {
    let mut texts = Vec::new();
    let left = measures::CARD_LEFT + measures::CARD_PAD_X;
    let top = measures::CARD_TOP + measures::CARD_PAD_Y;
    let bottom = measures::CARD_TOP + measures::card_height(height) - measures::CARD_PAD_Y;
    let mut y = top - scroll;
    let mut started = false;
    for note in notes {
        let rows = note_rows(note);
        let is_heading = matches!(note, NoteLine::Heading(_));
        if is_heading && started {
            y += measures::NOTES_SECTION_GAP;
        }
        let is_item = matches!(note, NoteLine::Item(_));
        for (index, row) in rows.iter().enumerate() {
            let mut at = Line {
                x: left,
                top: y,
                bottom,
                size: measures::NOTES_BODY_SIZE,
                is_bold: is_heading,
                color: theme.updates.text,
            };
            if is_item {
                if index == 0 {
                    push_if_visible(&mut texts, &at, BULLET);
                }
                at.x += measures::NOTES_BULLET_INDENT;
            }
            push_if_visible(&mut texts, &at, row);
            y += measures::NOTES_LINE;
        }
        if is_heading {
            y += measures::NOTES_TITLE_GAP;
            started = true;
        }
    }
    if is_test {
        y += measures::NOTES_SECTION_GAP;
        let at = Line {
            x: left,
            top: y,
            bottom,
            size: measures::HINT_SIZE,
            is_bold: false,
            color: theme.updates.secondary,
        };
        push_if_visible(
            &mut texts,
            &at,
            &truncate(test_warning(), measures::NOTES_BODY_MAX),
        );
    }
    texts
}

/// Dónde y cómo se dibuja una línea de las novedades.
struct Line {
    x: f32,
    top: f32,
    bottom: f32,
    size: f32,
    is_bold: bool,
    color: Color,
}

/// Añade la línea solo si cabe entera dentro de la tarjeta: al llegar a su
/// borde ya está bajo el desenfoque progresivo y desaparece sin cortes.
fn push_if_visible(texts: &mut Vec<Text>, at: &Line, content: &str) {
    let center_y = at.top + measures::NOTES_LINE / 2.0;
    let card_bottom = at.bottom + measures::CARD_PAD_Y;
    if at.top < measures::CARD_TOP + 2.0 || at.top + measures::NOTES_LINE > card_bottom - 2.0 {
        return;
    }
    texts.push(Text {
        x: at.x,
        center_y,
        content: content.to_owned(),
        size: at.size,
        is_bold: at.is_bold,
        color: at.color,
        align: TextAlign::Left,
    });
}
