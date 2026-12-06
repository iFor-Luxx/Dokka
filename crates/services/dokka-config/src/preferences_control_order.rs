//! Orden elegido del Centro de control en `preferences.txt`.
//!
//! Clave `menubar.control_order`: nombres en minúsculas separados por comas.
//! Lo desconocido se ignora y vacío es el orden de fábrica; lo que falte se
//! completa en orden de fábrica para nunca perder piezas.

use dokka_model::{ControlItem, ControlOrder};

/// Orden leído de `menubar.control_order`: los válidos en su orden y los que
/// falten en el orden de fábrica. Lo repetido vale una vez; lo mal escrito
/// se ignora y nunca falla.
pub(crate) fn parse_control_order(value: &str) -> ControlOrder {
    let mut named = Vec::with_capacity(13);
    for part in value.split(',') {
        let name = part.trim();
        if name.is_empty() {
            continue;
        }
        if let Some(item) = ControlItem::from_name(name) {
            named.push(item);
        }
    }
    ControlOrder::from_names_lossy(named)
}

/// Orden para escribir: trece nombres separados por comas.
pub(crate) fn format_control_order(order: ControlOrder) -> String {
    order
        .items()
        .iter()
        .copied()
        .map(ControlItem::name)
        .collect::<Vec<_>>()
        .join(",")
}
