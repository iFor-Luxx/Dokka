//! Cómo está acomodado el Centro de control: orden, tamaños y ocultos.
//!
//! `ControlArrangement` es pequeño y `Copy`: lo guarda Preferencias, lo
//! pinta el panel y lo cambia la isla al arrastrar, quitar o cambiar de
//! tamaño. Con los valores de fábrica cada pieza cae donde caía antes.

use super::control_item::{ControlItem, HiddenControls};

/// Tamaño de una pieza. No todas admiten los tres (`ControlItem::sizes`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlSize {
    Small,
    Medium,
    Large,
}

impl ControlSize {
    /// Nombre guardado, en minúsculas.
    pub fn name(self) -> &'static str {
        match self {
            Self::Small => "small",
            Self::Medium => "medium",
            Self::Large => "large",
        }
    }

    /// Tamaño con este nombre guardado, si está bien escrito.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "small" => Some(Self::Small),
            "medium" => Some(Self::Medium),
            "large" => Some(Self::Large),
            _ => None,
        }
    }
}

impl ControlItem {
    /// Tamaños que admite esta pieza, del más chico al más grande. Una pieza
    /// con un solo tamaño no muestra el menú de tamaños.
    pub fn sizes(self) -> &'static [ControlSize] {
        use ControlSize::{Large, Medium, Small};
        match self {
            Self::Network | Self::Settings | Self::Clock => &[Small, Medium],
            Self::DarkMode
            | Self::Bluetooth
            | Self::AirplaneMode
            | Self::BatterySaver
            | Self::DoNotDisturb
            | Self::KeepAwake => &[Small, Medium],
            Self::Music => &[Small, Medium, Large],
            Self::Brightness | Self::Sound => &[Small, Medium],
            _ => &[Small],
        }
    }

    /// Tamaño de fábrica (el que tenía antes de poder cambiarlo).
    pub fn default_size(self) -> ControlSize {
        match self {
            Self::Network | Self::Settings | Self::Music | Self::Brightness | Self::Sound => {
                ControlSize::Medium
            }
            _ => ControlSize::Small,
        }
    }

    /// Ancho y alto en celdas de la rejilla de cuatro columnas.
    /// Un tamaño que la pieza no admite se trata como el de fábrica.
    pub fn span(self, size: ControlSize) -> (usize, usize) {
        let size = if self.sizes().contains(&size) {
            size
        } else {
            self.default_size()
        };
        match (self, size) {
            (Self::Network | Self::Settings, ControlSize::Medium) => (2, 1),
            (Self::Clock, ControlSize::Medium) => (2, 1),
            (item, ControlSize::Medium) if item.is_extra() => (2, 1),
            (Self::Music, ControlSize::Small) => (2, 1),
            (Self::Music, ControlSize::Medium) => (2, 2),
            (Self::Music, ControlSize::Large) => (4, 2),
            (Self::Brightness | Self::Sound, ControlSize::Small) => (2, 1),
            (Self::Brightness | Self::Sound, _) => (4, 1),
            _ => (1, 1),
        }
    }
}

/// Orden completo (las 13 piezas, ocultas incluidas), tamaños y ocultos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlArrangement {
    order: [ControlItem; ControlItem::COUNT],
    sizes: [ControlSize; ControlItem::COUNT],
    hidden: HiddenControls,
}

impl Default for ControlArrangement {
    fn default() -> Self {
        Self::factory()
    }
}

impl ControlArrangement {
    /// Orden, tamaños y ocultos de fábrica.
    pub fn factory() -> Self {
        let mut sizes = [ControlSize::Small; ControlItem::COUNT];
        for item in ControlItem::FACTORY_ORDER {
            sizes[item as usize] = item.default_size();
        }
        // Las piezas añadidas después empiezan ocultas: el panel de fábrica no
        // crece y el usuario las añade desde la galería.
        let mut hidden = HiddenControls::empty();
        for item in ControlItem::EXTRAS {
            hidden.insert(item);
        }
        Self {
            order: ControlItem::FACTORY_ORDER,
            sizes,
            hidden,
        }
    }

    /// Arma desde lo guardado: `order` con lo repetido o desconocido ya
    /// descartado (lo que falte se añade al final en orden de fábrica);
    /// `sizes` ignora lo que la pieza no admite.
    pub fn from_saved(
        order: &[ControlItem],
        sizes: &[(ControlItem, ControlSize)],
        hidden: HiddenControls,
    ) -> Self {
        let mut result = Self::factory();
        let mut kept: Vec<ControlItem> = Vec::with_capacity(ControlItem::COUNT);
        for item in order {
            if !kept.contains(item) {
                kept.push(*item);
            }
        }
        for item in ControlItem::FACTORY_ORDER {
            if !kept.contains(&item) {
                kept.push(item);
            }
        }
        for (slot, item) in kept.into_iter().take(ControlItem::COUNT).enumerate() {
            result.order[slot] = item;
        }
        for (item, size) in sizes {
            result.set_size(*item, *size);
        }
        result.hidden = hidden;
        result
    }

    /// Las 13 piezas en el orden elegido, ocultas incluidas.
    pub fn order(&self) -> &[ControlItem; ControlItem::COUNT] {
        &self.order
    }

    /// Piezas no ocultas en el orden elegido (lo que recorre la rejilla).
    pub fn visible(&self) -> impl Iterator<Item = ControlItem> + '_ {
        self.order
            .iter()
            .copied()
            .filter(|item| !self.hidden.contains(*item))
    }

    pub fn hidden(&self) -> HiddenControls {
        self.hidden
    }

    pub fn is_hidden(&self, item: ControlItem) -> bool {
        self.hidden.contains(item)
    }

    /// Tamaño actual de esta pieza.
    pub fn size(&self, item: ControlItem) -> ControlSize {
        self.sizes[item as usize]
    }

    /// Ancho y alto en celdas con el tamaño actual.
    pub fn span(&self, item: ControlItem) -> (usize, usize) {
        item.span(self.size(item))
    }

    /// Cambia el tamaño si la pieza lo admite; devuelve si cambió algo.
    pub fn set_size(&mut self, item: ControlItem, size: ControlSize) -> bool {
        if !item.sizes().contains(&size) || self.sizes[item as usize] == size {
            return false;
        }
        self.sizes[item as usize] = size;
        true
    }

    /// Oculta la pieza (conserva su sitio en el orden y su tamaño).
    pub fn hide(&mut self, item: ControlItem) {
        self.hidden.insert(item);
    }

    /// Vuelve a mostrar la pieza al final de la rejilla.
    pub fn show_at_end(&mut self, item: ControlItem) {
        self.hidden.remove(item);
        self.move_before(item, None);
    }

    /// Mueve la pieza justo antes de `before` (o al final si es `None`).
    /// Si `before` es la propia pieza o no cambia nada, no hace nada.
    pub fn move_before(&mut self, item: ControlItem, before: Option<ControlItem>) {
        if before == Some(item) {
            return;
        }
        let mut list: Vec<ControlItem> =
            self.order.iter().copied().filter(|i| *i != item).collect();
        let at = before
            .and_then(|target| list.iter().position(|i| *i == target))
            .unwrap_or(list.len());
        list.insert(at, item);
        for (slot, entry) in list.into_iter().enumerate() {
            self.order[slot] = entry;
        }
    }

    /// `true` si todo está como de fábrica.
    pub fn is_factory(&self) -> bool {
        *self == Self::factory()
    }
}
