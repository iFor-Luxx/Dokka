//! Parte las novedades en líneas que caben en la tarjeta.
//!
//! La isla no mide fuentes: corta por palabras con un tope de letras por
//! línea, calculado a ojo para el tamaño de las novedades.

use dokka_model::NoteLine;
use dokka_theme::updates as measures;

/// Parte `text` en líneas de como mucho `max` letras, sin cortar palabras.
/// Una palabra más larga que `max` ocupa su propia línea entera.
pub(crate) fn wrap(text: &str, max: usize) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let needed = current.chars().count() + word.chars().count() + 1;
        if !current.is_empty() && needed > max {
            rows.push(std::mem::take(&mut current));
        }
        if !current.is_empty() {
            current.push(' ');
        }
        current.push_str(word);
    }
    if !current.is_empty() {
        rows.push(current);
    }
    rows
}

/// Líneas de una novedad ya partidas, según su clase.
pub(crate) fn note_rows(note: &NoteLine) -> Vec<String> {
    match note {
        NoteLine::Heading(line) => wrap(line, measures::NOTES_HEADING_MAX),
        NoteLine::Text(line) => wrap(line, measures::NOTES_BODY_MAX),
        NoteLine::Item(line) => wrap(line, measures::NOTES_ITEM_MAX),
    }
}
