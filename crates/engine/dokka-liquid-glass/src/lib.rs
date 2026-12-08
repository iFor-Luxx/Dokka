//! Movimiento elástico "Liquid Glass", reutilizable en cualquier forma.

mod field;
mod fuse;
mod motion;
mod outline;
mod shape;
mod spring;

pub use fuse::{Fusion, fluid_blend, fuse};
pub use motion::LiquidMotion;
