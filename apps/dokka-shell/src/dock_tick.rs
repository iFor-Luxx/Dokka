//! Cadencia del `Tick` del dock: lo barato cada segundo, lo caro cada poco.
//!
//! Releer si la barra de Windows sigue oculta y si una app ocupa la pantalla
//! cuesta llamadas al sistema; basta cada 5 segundos (en `Refresh` siguen
//! igual, porque vienen de avisos de Windows). El reloj, la papelera y lo
//! demás siguen cada segundo en `handle_event`.

use std::error::Error;

use dokka_win_surface::Surface;

use crate::dock_session::DockSession;

/// `Tick` del dock: la barra de Windows y la oclusión se releen cada 5
/// segundos (con su `resize`, que ya olvida la escena dibujada).
pub(crate) fn tick_dock(
    session: &mut DockSession,
    surface: &mut Surface,
) -> Result<(), Box<dyn Error>> {
    session.dock_ticks += 1;
    if !session.dock_ticks.is_multiple_of(5) {
        return Ok(());
    }
    crate::taskbar_mode::keep_taskbar_hidden(session);
    if session.refresh_occlusion() {
        session.resize(surface)?;
    }
    Ok(())
}
