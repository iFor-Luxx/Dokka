//! Interruptores del sistema del Centro de control: lectura y cambio.
//!
//! La isla guarda el último estado y decide el gesto; aquí solo se conecta con
//! `SystemToggles` (lento en su propio hilo, `read` da lo último conocido).
//! La relectura se pide al abrir el centro y cada ~2 s con el centro abierto,
//! nunca con el centro cerrado. Sin servicio, los 6 salen "No disponible".

use dokka_contracts::SystemToggles;
use dokka_model::{SystemToggle, SystemToggleStates};

use crate::dock_session::DockSession;

/// Pasa a la isla el último estado conocido de los 6; sin servicio, todo
/// queda como no disponible. Barato y sin esperar: el hilo ya hizo el trabajo.
/// Solo cambia la isla si es distinto, para no repintar de más.
pub(crate) fn refresh_toggles(session: &mut DockSession) {
    let mut states = SystemToggleStates::default();
    if let Some(service) = session.system_toggles.as_ref() {
        for toggle in SystemToggle::ALL {
            states.set(toggle, service.read(toggle));
        }
    }
    session.menubar.set_system_toggles(states);
}

/// Pide releer en segundo plano (sin bloquear).
/// Llamar al abrir el centro de control y cada ~2 s con él abierto; el valor
/// llega en los `Tick` siguientes por `refresh_toggles`.
pub(crate) fn request_toggles(session: &DockSession) {
    let Some(service) = session.system_toggles.as_ref() else {
        return;
    };
    service.refresh();
}

/// Con el centro abierto se relee cada ~2 s (`Tick` de 1 s).
/// Con el centro cerrado no se sondea.
pub(crate) fn tick_toggles(session: &mut DockSession) {
    if session.menubar.tray_kind() != Some(dokka_menubar::TrayKind::ControlCenter) {
        return;
    }
    if session.menubar_ticks.is_multiple_of(2) {
        request_toggles(session);
    }
    refresh_toggles(session);
}

/// Pone el interruptor en este valor; si falla se registra y se sigue, sin
/// cerrar nada. La isla ya adelantó el estado: la lectura real lo confirma
/// en los `Tick` siguientes.
pub(crate) fn set_system_toggle(session: &mut DockSession, toggle: SystemToggle, on: bool) {
    let Some(service) = session.system_toggles.as_ref() else {
        return;
    };
    if let Err(error) = service.set(toggle, on) {
        eprintln!("Dokka no pudo cambiar el interruptor: {error}");
    }
}
