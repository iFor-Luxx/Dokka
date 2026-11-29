//! Batería de la barra: lector de Windows y relecturas.
//!
//! La isla guarda la lista y decide el icono y el panel; aquí solo se
//! mantiene `WindowsBatteries` como `Option` en la sesión. Nace apagado y
//! se enciende con Preferencias. Un error se registra una vez y la parte
//! queda apagada, sin afectar al resto de la barra.

use dokka_contracts::BatteryStatus;
use dokka_win_battery::WindowsBatteries;

use crate::dock_session::DockSession;

/// Cada cuántos `Tick` se pide leer con el panel abierto (30 s).
const REFRESH_TICKS: u64 = 30;

/// Crea el lector y aplica lo guardado en Preferencias.
/// Llamar una vez al arrancar, antes de dibujar.
pub(crate) fn setup_battery(session: &mut DockSession) {
    session.batteries = Some(WindowsBatteries::new());
    apply_battery(session);
}

/// Aplica el interruptor y las consultas por receptor USB.
/// Con la batería apagada no se consulta nada y la lista queda vacía.
pub(crate) fn apply_battery(session: &mut DockSession) {
    let enabled = session.preferences.menubar.battery;
    let receivers = session.preferences.menubar.battery_receivers;
    let Some(reader) = session.batteries.as_ref() else {
        return;
    };
    reader.set_enabled(enabled);
    reader.set_receiver_reading(receivers);
    if !enabled {
        session.menubar.set_batteries(Vec::new());
    }
}

/// Pasa la lista a la isla solo si cambió desde el último `Tick`.
pub(crate) fn refresh_battery(session: &mut DockSession) {
    let Some(reader) = session.batteries.as_ref() else {
        return;
    };
    let list = reader.batteries();
    if list != session.menubar_batteries() {
        session.menubar.set_batteries(list);
    }
}

/// Pide leer ya, sin esperar al siguiente turno.
pub(crate) fn request_battery(session: &DockSession) {
    let Some(reader) = session.batteries.as_ref() else {
        return;
    };
    reader.request_refresh();
}

/// Con el panel abierto se relee cada 30 segundos.
pub(crate) fn tick_battery(session: &mut DockSession) {
    if session.menubar.tray_kind() != Some(dokka_menubar::TrayKind::Battery) {
        return;
    }
    if session.menubar_ticks.is_multiple_of(REFRESH_TICKS) {
        request_battery(session);
    }
}
