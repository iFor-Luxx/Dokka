//! Tarjeta de actualización que cuelga del icono de la barra.
//!
//! Un solo cristal claro con la insignia azul, el título con la versión,
//! la descripción en dos líneas y dos botones abajo del mismo ancho:
//! "Más tarde" y "Instalar" ("Probar" con versión de prueba).

mod hit;
mod icons;
mod layout;
mod props;
mod texts;
mod view;

pub use hit::{UpdateCardHit, update_card_hit};
pub use icons::UpdateCardIcons;
pub use props::UpdateCardProps;
pub use view::{update_card_panel, update_card_size};
