//! Controles del Centro de control y qué conjunto está oculto.
//!
//! `ControlItem` es cada pieza en su orden de fábrica; `HiddenControls` es
//! el conjunto de ocultos como máscara de bits (`Copy`, pequeño).

/// Cada pieza del Centro de control, en su orden de fábrica.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlItem {
    Network,
    Music,
    Desktop,
    Lock,
    Settings,
    TaskView,
    Project,
    Brightness,
    Sound,
    Calculator,
    ScreenClip,
    Clock,
    TaskManager,
}

impl ControlItem {
    /// Orden de fábrica, de arriba a abajo en la rejilla llena.
    pub const FACTORY_ORDER: [Self; 13] = [
        Self::Network,
        Self::Music,
        Self::Desktop,
        Self::Lock,
        Self::Settings,
        Self::TaskView,
        Self::Project,
        Self::Brightness,
        Self::Sound,
        Self::Calculator,
        Self::ScreenClip,
        Self::Clock,
        Self::TaskManager,
    ];

    /// Nombre guardado en `menubar.hidden_controls`, en minúsculas.
    pub fn name(self) -> &'static str {
        match self {
            Self::Network => "network",
            Self::Music => "music",
            Self::Desktop => "desktop",
            Self::Lock => "lock",
            Self::Settings => "settings",
            Self::TaskView => "task_view",
            Self::Project => "project",
            Self::Brightness => "brightness",
            Self::Sound => "sound",
            Self::Calculator => "calculator",
            Self::ScreenClip => "screen_clip",
            Self::Clock => "clock",
            Self::TaskManager => "task_manager",
        }
    }

    /// Pieza con este nombre guardado, si está bien escrita.
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "network" => Some(Self::Network),
            "music" => Some(Self::Music),
            "desktop" => Some(Self::Desktop),
            "lock" => Some(Self::Lock),
            "settings" => Some(Self::Settings),
            "task_view" => Some(Self::TaskView),
            "project" => Some(Self::Project),
            "brightness" => Some(Self::Brightness),
            "sound" => Some(Self::Sound),
            "calculator" => Some(Self::Calculator),
            "screen_clip" => Some(Self::ScreenClip),
            "clock" => Some(Self::Clock),
            "task_manager" => Some(Self::TaskManager),
            _ => None,
        }
    }
}

/// Conjunto de controles ocultos, como máscara de bits. Vacío por defecto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct HiddenControls(u16);

impl HiddenControls {
    /// Sin nada oculto.
    pub fn empty() -> Self {
        Self(0)
    }

    /// `true` si este control está oculto.
    pub fn contains(self, item: ControlItem) -> bool {
        self.0 & (1 << (item as u16)) != 0
    }

    /// Oculta este control.
    pub fn insert(&mut self, item: ControlItem) {
        self.0 |= 1 << (item as u16);
    }

    /// Vuelve a mostrar este control.
    pub fn remove(&mut self, item: ControlItem) {
        self.0 &= !(1 << (item as u16));
    }
}

/// Orden elegido por el usuario para las piezas del Centro de control.
/// Siempre trae las 13 piezas una vez: así un archivo viejo o roto nunca
/// pierde piezas al leerlo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ControlOrder([ControlItem; 13]);

impl Default for ControlOrder {
    fn default() -> Self {
        Self(ControlItem::FACTORY_ORDER)
    }
}

impl ControlOrder {
    /// Las 13 piezas en el orden elegido.
    pub fn items(self) -> [ControlItem; 13] {
        self.0
    }

    /// Orden desde piezas ya leídas: toma las que lleguen sin repetir y
    /// añade al final, en orden de fábrica, las que falten.
    pub fn from_names_lossy(items: impl IntoIterator<Item = ControlItem>) -> Self {
        let mut kept: Vec<ControlItem> = Vec::with_capacity(13);
        for item in items {
            if !kept.contains(&item) {
                kept.push(item);
            }
        }
        for item in ControlItem::FACTORY_ORDER {
            if !kept.contains(&item) {
                kept.push(item);
            }
        }
        let mut order = ControlItem::FACTORY_ORDER;
        for (slot, item) in kept.into_iter().take(13).enumerate() {
            order[slot] = item;
        }
        Self(order)
    }

    /// Saca `item` de su sitio y lo deja justo antes de `target`; si
    /// `item` estaba antes que `target`, queda justo después (así arrastrar
    /// hacia abajo también cambia el orden). Igual pieza, sin cambios.
    pub fn move_before(&mut self, item: ControlItem, target: ControlItem) {
        if item == target {
            return;
        }
        let mut placed: Vec<ControlItem> = self.0.to_vec();
        let mut item_at = None;
        let mut target_at = None;
        for (index, placed_item) in placed.iter().enumerate() {
            if *placed_item == item {
                item_at = Some(index);
            }
            if *placed_item == target {
                target_at = Some(index);
            }
        }
        let (Some(item_index), Some(target_index)) = (item_at, target_at) else {
            return;
        };
        let was_before = item_index < target_index;
        placed.remove(item_index);
        let mut insert_at = None;
        for (index, placed_item) in placed.iter().enumerate() {
            if *placed_item == target {
                insert_at = Some(index);
                break;
            }
        }
        let Some(found) = insert_at else {
            return;
        };
        let at = if was_before { found + 1 } else { found };
        if at <= placed.len() {
            placed.insert(at, item);
        } else {
            return;
        }
        for (slot, placed_item) in placed.into_iter().take(13).enumerate() {
            self.0[slot] = placed_item;
        }
    }
}
