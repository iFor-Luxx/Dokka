//! Motor líquido: da a cualquier pieza un movimiento elástico y aspecto de
//! cristal. Con `Liquid` se enciende con el cursor, crece al mantenerla pulsada,
//! se deja arrastrar un poco como una goma y vuelve a su sitio rebotando. Con
//! `Bud` y `budding` deja salir gotas de una cápsula, con `Glide` crece o se
//! encoge frenando, sin rebotar, con `Lens` un tirador cruza hecho cristal y con
//! `Swell` se abre en lente mientras se mantiene. Con `Unfold` un botón se
//! despliega en una tarjeta y con `fuse` las formas que se acercan se funden
//! como un fluido. Con `Bounce` una pieza sale pasándose un poco y se asienta.
//!
//! No dibuja ni lee el ratón: la app le avisa de lo que pasa, le pide un paso en
//! cada fotograma y coloca con él las formas de su componente.

mod bounce;
mod bud;
mod fusion;
mod glide;
mod lens;
mod liquid;
mod spring;
mod swell;
mod unfold;

pub use bounce::Bounce;
pub use bud::{Bud, Budding, Droplet, Neck, budding};
pub use fusion::{Fusion, fluid_blend, fuse};
pub use glide::Glide;
pub use lens::Lens;
pub use liquid::Liquid;
pub use swell::{Swell, lens_panel};
pub use unfold::Unfold;
