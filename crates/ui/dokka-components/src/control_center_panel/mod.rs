//! Centro de control estilo Tahoe: rejilla de cuatro columnas que reparte
//! los controles visibles en el orden elegido al primer hueco libre (con
//! valores de fábrica cae donde caía). Una carpeta por zona (`capsules`,
//! `music`, `circles`, `slider`, `brightness`) con ayudas comunes en `paint`,
//! el reparto en `layout` (también con `ControlArrangement` para el
//! arrastre), la burbuja de editar con sus botones "−" en `edit`, el destino
//! del arrastre en `drag` y su escena en `drag_view` (hueco en `drop_hole`,
//! pieza levantada en `lifted`).
//! No conoce ninguna isla ni llama a Windows:
//! describe qué dibujar y qué zona se pulsa.

mod brightness;
mod capsules;
mod circles;
mod drag;
mod drag_view;
mod drop_hole;
mod edit;
mod hit;
mod icons;
mod layout;
mod lifted;
mod motion;
mod music;
mod paint;
mod piece_at;
mod piece_geometry;
mod preview;
mod props;
mod sizes;
mod slider;
mod toggles;
mod view;

pub use drag::{ControlDrag, drop_target};
pub use hit::{control_center_brightness_value, control_center_hit, control_center_slider_value};
pub use icons::ControlCenterIcons;
pub use motion::{ControlRects, control_target_rects};
pub use piece_at::control_item_at;
pub(crate) use preview::{preview_panels, preview_size};
pub use props::{ControlCenterHit, ControlCenterProps};
pub use view::{control_center_panel, control_center_size};
