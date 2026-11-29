//! Acceso a colecciones HID por receptor USB.
//!
//! Solo describe y abre; las preguntas de lectura viven en `receivers/`.

mod battery;
mod device;
mod handle;

pub(crate) use battery::read_percent;
pub(crate) use device::{Device, enumerate};
pub(crate) use handle::{Handle, READ_TIMEOUT_MS};
