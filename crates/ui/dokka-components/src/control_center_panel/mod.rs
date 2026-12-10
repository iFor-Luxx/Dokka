//! Centro de control estilo Tahoe: rejilla de cuatro columnas que reparte
//! los controles visibles en el orden de fábrica (red, música, círculos,
//! Preferencias, Pantalla a todo lo ancho si hay brillo DDC, Sonido igual y
//! cuatro círculos al reacomodarse). Una carpeta por zona (`capsules`,
//! `music`, `circles`, `slider`, `brightness`) con ayudas comunes en `paint`,
//! el reparto en `layout` y la burbuja de editar con sus botones "−" en
//! `edit`. No conoce ninguna isla ni llama a Windows:
//! describe qué dibujar y qué zona se pulsa.

mod brightness;
mod capsules;
mod circles;
mod edit;
mod fluid;
mod ghost;
mod hit;
mod icons;
mod layout;
mod music;
mod paint;
mod piece_rects;
mod preview;
mod props;
mod slider;
mod targets;
mod view;

pub use hit::{
    control_center_brightness_value, control_center_circle_slot, control_center_hit,
    control_center_liquid_at, control_center_piece_at, control_center_slider_value,
};
pub use icons::ControlCenterIcons;
pub(crate) use preview::{preview_panels, preview_size};
pub use props::{ControlCenterHit, ControlCenterProps, ControlMotionRects};
pub use targets::{control_center_cell_at, control_center_row_bands, control_center_targets};
pub use view::{control_center_lenses, control_center_panel, control_center_size};
