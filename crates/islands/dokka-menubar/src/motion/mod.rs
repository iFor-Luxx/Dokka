//! Sin animación de entrada: la franja siempre está en reposo y el menú vale 1,
//! como el menú del dock. La salida del centro la anima Composition por
//! piezas con la orden de `logic/control_dismiss.rs`: la isla solo guarda el
//! destino y el tiempo hasta el cierre real.

mod menu_motion;

pub(crate) use menu_motion::{glide_plate, resistance, settle_flex};
