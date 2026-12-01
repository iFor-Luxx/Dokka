//! Qué icono de la barra superior enseña cada control del centro.
//!
//! Solo red, sonido y música tienen su icono fuera del centro (`ShowInMenubar`
//! lo enciende); el resto vive solo dentro y no enciende nada en la barra.

use super::control_item::ControlItem;
use super::preferences::MenubarItem;

impl ControlItem {
    /// Icono de la barra que enseña este control, si tiene alguno.
    pub fn bar_item(self) -> Option<MenubarItem> {
        match self {
            Self::Network => Some(MenubarItem::Network),
            Self::Sound => Some(MenubarItem::Volume),
            Self::Music => Some(MenubarItem::Music),
            _ => None,
        }
    }
}
