//! Energía del panel de batería: lector de Windows y relecturas.
//!
//! La isla guarda el estado y decide el panel; aquí solo se mantiene
//! `WindowsEnergy` como `Option` en la sesión. Nace apagado y se enciende
//! solo con batería y energía en Preferencias. Un error no cierra Dokka:
//! el lector falla solo y la parte queda apagada o con su último dato.
//!
//! Se compara con el último valor leído del lector (guardado en la sesión),
//! no con el de la isla: la isla marca el modo al pulsar antes de que el
//! lector lo confirme.

use dokka_contracts::EnergyStatus as _;
use dokka_model::EnergyState;
use dokka_win_power::WindowsEnergy;

use crate::dock_session::DockSession;

/// Cada cuántos `Tick` se pide leer con el panel abierto (30 s).
const REFRESH_TICKS: u64 = 30;

/// Crea el lector y aplica lo guardado en Preferencias.
/// Llamar una vez al arrancar, antes de dibujar.
pub(crate) fn setup_energy(session: &mut DockSession) {
    session.energy = Some(WindowsEnergy::new());
    apply_energy(session);
}

/// Aplica los interruptores de batería y energía.
/// Con la energía apagada no se consulta nada y el panel queda sin energía.
pub(crate) fn apply_energy(session: &mut DockSession) {
    let enabled = session.preferences.menubar.battery && session.preferences.menubar.battery_energy;
    let Some(reader) = session.energy.as_ref() else {
        return;
    };
    reader.set_enabled(enabled);
    if !enabled {
        session.energy_last = EnergyState::default();
        session
            .menubar
            .set_energy(EnergyState::default(), Vec::new());
    }
}

/// Pasa el estado a la isla solo si cambió respecto al último leído.
pub(crate) fn refresh_energy(session: &mut DockSession) {
    let Some(reader) = session.energy.as_ref() else {
        return;
    };
    let state = reader.energy();
    if state == session.energy_last {
        return;
    }
    let icons: Vec<Option<std::sync::Arc<dokka_scene::Bitmap>>> = state
        .apps
        .iter()
        .map(|app| session.icons.icon_for(&app.executable))
        .collect();
    session.menubar.set_energy(state.clone(), icons);
    session.energy_last = state;
}

/// Pide leer ya, sin esperar al siguiente turno.
pub(crate) fn request_energy(session: &DockSession) {
    let Some(reader) = session.energy.as_ref() else {
        return;
    };
    reader.request_refresh();
}

/// Con el panel abierto se relee cada 30 segundos.
pub(crate) fn tick_energy(session: &mut DockSession) {
    if session.menubar.tray_kind() != Some(dokka_menubar::TrayKind::Battery) {
        return;
    }
    if session.menubar_ticks.is_multiple_of(REFRESH_TICKS) {
        request_energy(session);
    }
}

/// Cambia el modo de energía de Windows; la relectura lo confirma.
pub(crate) fn set_energy_mode(session: &DockSession, mode: dokka_model::EnergyMode) {
    let Some(reader) = session.energy.as_ref() else {
        return;
    };
    reader.set_mode(mode);
}
