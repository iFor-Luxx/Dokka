use dokka_scene::{Color, Drawing};

/// Dibuja un icono con el color que toque. Las funciones de `dokka-icons` sirven
/// tal cual.
pub type IconBuilder = fn(Color) -> Drawing;

/// Cómo es el menú.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum DropdownStyle {
    /// Acciones grandes con icono; el menú queda centrado sobre su botón.
    #[default]
    Actions,
    /// Más recogido, para un botón redondo de tres puntos: crece desde él hacia
    /// abajo y a la izquierda.
    Compact,
}

/// Una acción del menú.
#[derive(Debug, Clone, Default)]
pub struct DropdownItem {
    /// Texto.
    pub label: String,
    /// Icono a la izquierda.
    pub icon: Option<IconBuilder>,
    /// Borra o no se puede deshacer: va en rojo.
    pub destructive: bool,
}

/// Una fila del menú.
#[derive(Debug, Clone)]
pub enum DropdownRow {
    /// Acción.
    Item(DropdownItem),
    /// Línea entre grupos.
    Separator,
}

impl DropdownRow {
    /// Una acción con solo texto; se completa con los demás métodos.
    pub fn item(label: impl Into<String>) -> Self {
        Self::Item(DropdownItem {
            label: label.into(),
            ..DropdownItem::default()
        })
    }

    /// Con icono.
    pub fn icon(mut self, icon: IconBuilder) -> Self {
        if let Self::Item(item) = &mut self {
            item.icon = Some(icon);
        }
        self
    }

    /// De peligro.
    pub fn destructive(mut self) -> Self {
        if let Self::Item(item) = &mut self {
            item.destructive = true;
        }
        self
    }

    /// `true` si se puede resaltar y elegir.
    pub(crate) fn selectable(&self) -> bool {
        matches!(self, Self::Item(_))
    }
}
