//! Accesorios con receptor USB.
//!
//! Enumera una vez y reparte entre familias; solo declara y junta.

mod compx_mouse;
mod corsair_void;
mod sonix_keyboard;
mod standard_usage;

use crate::hid;
use crate::reading::Reading;

pub(crate) fn read() -> Vec<Reading> {
    let devices = hid::enumerate();
    let mut out = Vec::new();
    // Cada familia devuelve lo suyo; un fallo no resta a las demás.
    out.extend(corsair_void::read(&devices));
    out.extend(compx_mouse::read(&devices));
    out.extend(sonix_keyboard::read(&devices));
    out.extend(standard_usage::read(&devices));
    out
}
