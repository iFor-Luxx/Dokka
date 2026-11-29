//! Lo que Windows ya sabe: equipo, Bluetooth y mandos.

use crate::reading::Reading;

mod bluetooth;
mod computer;
mod device_list;
mod gamepad;

/// Una lectura por fuente; si una falla, las demás siguen.
pub(crate) fn read() -> Vec<Reading> {
    let mut readings = Vec::new();
    if let Some(computer) = computer::read() {
        readings.push(computer);
    }
    readings.extend(bluetooth::read());
    readings.extend(gamepad::read());
    readings
}
