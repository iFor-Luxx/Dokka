//! Orden, tamaños y ocultos del Centro de control en `preferences.txt`.
//!
//! Claves `menubar.hidden_controls` (compatibilidad: nombres en minúsculas
//! separados por comas), `menubar.control_order` (nombres de `ControlItem`
//! en el orden elegido) y `menubar.control_sizes` (`pieza:tamaño` separados
//! por comas, solo los distintos de fábrica). Lo mal escrito, repetido o
//! desconocido se ignora y queda de fábrica (vía `from_saved`).
//!
//! Las piezas añadidas después (`ControlItem::EXTRAS`) empiezan ocultas: no
//! salen en `hidden_controls` y las visibles se listan en
//! `menubar.shown_extras`. Así un archivo antiguo sigue valiendo y no le
//! aparecen piezas nuevas sin pedirlas.

use dokka_model::{ControlArrangement, ControlItem, ControlSize, HiddenControls};

/// Ocultos leídos de `menubar.hidden_controls`: nombres en minúsculas
/// separados por comas; lo desconocido se ignora y vacío es nada oculto.
pub(crate) fn parse_hidden(value: &str) -> HiddenControls {
    let mut hidden = HiddenControls::empty();
    for part in value.split(',') {
        let name = part.trim();
        if name.is_empty() {
            continue;
        }
        if let Some(item) = ControlItem::from_name(name)
            && !item.is_extra()
        {
            hidden.insert(item);
        }
    }
    hidden
}

/// Ocultos para escribir: nombres en el orden de fábrica, sin lo visible ni
/// las piezas añadidas después (esas van en `shown_extras`).
pub(crate) fn format_hidden(hidden: HiddenControls) -> String {
    ControlItem::FACTORY_ORDER
        .into_iter()
        .filter(|item| !item.is_extra() && hidden.contains(*item))
        .map(ControlItem::name)
        .collect::<Vec<_>>()
        .join(",")
}

/// Piezas añadidas después y visibles, leídas de `menubar.shown_extras`.
pub(crate) fn parse_shown_extras(value: &str) -> Vec<ControlItem> {
    value
        .split(',')
        .filter_map(|part| ControlItem::from_name(part.trim()))
        .filter(|item| item.is_extra())
        .collect()
}

/// Piezas añadidas después que están visibles, para escribir; vacío si ninguna.
pub(crate) fn format_shown_extras(hidden: HiddenControls) -> String {
    ControlItem::EXTRAS
        .into_iter()
        .filter(|item| !hidden.contains(*item))
        .map(ControlItem::name)
        .collect::<Vec<_>>()
        .join(",")
}

/// Orden leído de `menubar.control_order`: solo los nombres conocidos, sin
/// repetir; lo que falte lo añade `from_saved` en orden de fábrica.
pub(crate) fn parse_control_order(value: &str) -> Vec<ControlItem> {
    let mut kept = Vec::new();
    for part in value.split(',') {
        let Some(item) = ControlItem::from_name(part.trim()) else {
            continue;
        };
        if !kept.contains(&item) {
            kept.push(item);
        }
    }
    kept
}

/// Orden para escribir: todos los nombres en el orden elegido.
pub(crate) fn format_control_order(arrangement: &ControlArrangement) -> String {
    arrangement
        .order()
        .iter()
        .map(|item| item.name())
        .collect::<Vec<_>>()
        .join(",")
}

/// Tamaños leídos de `menubar.control_sizes` (`pieza:tamaño` separados por
/// comas); lo mal escrito o desconocido se ignora y `from_saved` descarta lo
/// que la pieza no admite.
pub(crate) fn parse_control_sizes(value: &str) -> Vec<(ControlItem, ControlSize)> {
    let mut kept = Vec::new();
    for part in value.split(',') {
        let Some((item_name, size_name)) = part.split_once(':') else {
            continue;
        };
        let (Some(item), Some(size)) = (
            ControlItem::from_name(item_name.trim()),
            ControlSize::from_name(size_name.trim()),
        ) else {
            continue;
        };
        kept.push((item, size));
    }
    kept
}

/// Tamaños para escribir: solo los distintos del tamaño de fábrica, en orden
/// de fábrica para que el archivo sea estable.
pub(crate) fn format_control_sizes(arrangement: &ControlArrangement) -> String {
    ControlItem::FACTORY_ORDER
        .into_iter()
        .filter(|item| arrangement.size(*item) != item.default_size())
        .map(|item| format!("{}:{}", item.name(), arrangement.size(item).name()))
        .collect::<Vec<_>>()
        .join(",")
}

/// `true` si el orden es el de fábrica.
pub(crate) fn control_order_is_factory(arrangement: &ControlArrangement) -> bool {
    arrangement.order() == &ControlItem::FACTORY_ORDER
}

/// `true` si todos los tamaños son los de fábrica.
pub(crate) fn control_sizes_are_factory(arrangement: &ControlArrangement) -> bool {
    ControlItem::FACTORY_ORDER
        .into_iter()
        .all(|item| arrangement.size(item) == item.default_size())
}

/// Tamaños actuales como lista completa, para conservarlos al cambiar el
/// orden o los ocultos.
fn current_sizes(arrangement: &ControlArrangement) -> Vec<(ControlItem, ControlSize)> {
    ControlItem::FACTORY_ORDER
        .into_iter()
        .map(|item| (item, arrangement.size(item)))
        .collect()
}

/// Orden actual como lista, para conservarlo al cambiar tamaños u ocultos.
fn current_order(arrangement: &ControlArrangement) -> Vec<ControlItem> {
    arrangement.order().to_vec()
}

/// Mismo arreglo con otros ocultos, conservando orden, tamaños y lo que ya
/// se sabe de las piezas añadidas después (eso lo dice `shown_extras`).
pub(crate) fn with_hidden(
    current: &ControlArrangement,
    mut hidden: HiddenControls,
) -> ControlArrangement {
    for item in ControlItem::EXTRAS {
        if current.is_hidden(item) {
            hidden.insert(item);
        } else {
            hidden.remove(item);
        }
    }
    ControlArrangement::from_saved(&current_order(current), &current_sizes(current), hidden)
}

/// Mismo arreglo con estas piezas añadidas después visibles y las otras
/// ocultas; lo demás no cambia.
pub(crate) fn with_shown_extras(
    current: &ControlArrangement,
    shown: &[ControlItem],
) -> ControlArrangement {
    let mut hidden = current.hidden();
    for item in ControlItem::EXTRAS {
        if shown.contains(&item) {
            hidden.remove(item);
        } else {
            hidden.insert(item);
        }
    }
    ControlArrangement::from_saved(&current_order(current), &current_sizes(current), hidden)
}

/// Mismo arreglo con otro orden guardado, conservando tamaños y ocultos.
pub(crate) fn with_order(
    current: &ControlArrangement,
    order: &[ControlItem],
) -> ControlArrangement {
    ControlArrangement::from_saved(order, &current_sizes(current), current.hidden())
}

/// Mismo arreglo con otros tamaños guardados, conservando orden y ocultos.
pub(crate) fn with_sizes(
    current: &ControlArrangement,
    sizes: &[(ControlItem, ControlSize)],
) -> ControlArrangement {
    ControlArrangement::from_saved(&current_order(current), sizes, current.hidden())
}
