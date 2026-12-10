//! Menú desplegable: un botón se convierte en una lista corta de acciones, con
//! separadores y acciones de peligro, en dos estilos (ver [`DropdownStyle`]).
//!
//! No guarda estado: tu aplicación le da las acciones y cuál está resaltada,
//! decide cuándo abrirlo y qué hace cada una.

mod drop;
mod layout;
mod props;
mod view;

pub use drop::{DropFrame, DropdownDrop};
pub use layout::{dropdown_menu_bounds, dropdown_menu_hit, dropdown_menu_next, dropdown_menu_size};
pub use props::{DropdownItem, DropdownRow, DropdownStyle, IconBuilder};
pub use view::dropdown_menu;
