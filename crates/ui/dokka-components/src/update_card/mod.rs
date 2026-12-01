//! Tarjeta de actualización que cuelga del icono de la barra.
//!
//! Un solo cristal con la insignia azul, el título con la versión, el
//! subtítulo y el botón "Ver". El punto naranja vive en el icono de la
//! barra, no aquí.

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
