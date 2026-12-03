//! El dock solo se repinta si algo cambió (como `menubar_painted`).
//!
//! `render()` reconstruía la escena y llamaba a `renderer.draw` tras cada
//! evento, también con el cursor quieto: cada `Tick` repintaba lo mismo y cada
//! movimiento de ratón reconstruía iconos y etiquetas. Aquí se guarda la última
//! escena dibujada y se salta `draw` si la nueva es igual (`Scene` es
//! `PartialEq`; el resto de `render()` sigue igual).
//!
//! Solo se salta `draw`: la superpuesta, la vista grande, las zonas activas,
//! el Launchpad, los ajustes y la barra siguen como siempre, porque dependen
//! de la ventana y del cursor además de la escena.
//!
//! Hay que dibujar aunque la escena sea igual cuando cambia lo que la rodea:
//! - Primera vez (aún no hay escena guardada).
//! - La ventana se recolocó: el árbol visual sobrevive al movimiento, pero se
//!   dibuja igual para no dejar un fotograma viejo tras cambiar tamaño,
//!   posición, ocultado u oclusión. `dock_fit.rs` olvida la escena guardada
//!   con `forget` dentro de `resize` y `apply_hide`, así quedan cubiertos
//!   todos los que las llaman sin duplicar su fórmula aquí.
//! - El tema cambió de objeto (hoy es fijo): sus colores ya van en la escena,
//!   así que un tema distinto dibuja solo.
//! - Falló el `draw` anterior: no se guarda nada hasta que dibuja bien.
//!
//! Las animaciones no necesitan trato especial: la entrada (fondo e iconos que
//! crecen), la lupa, los saltos y el ocultado total cambian la escena en cada
//! fotograma, así que ya piden dibujar solas; la entrada del centro de la
//! barra la lanza aparte `menubar.rs`. Las miniaturas son DWM en vivo: una vez
//! registradas siguen actualizándose solas y `show` solo recoloca.

use std::error::Error;

use dokka_scene::Scene;

use crate::dock_session::DockSession;

/// Última escena del dock ya dibujada.
pub(crate) struct DockPaint {
    scene: Option<Scene>,
}

impl DockPaint {
    pub(crate) fn new() -> Self {
        Self { scene: None }
    }

    /// Olvida la escena dibujada para forzar el próximo dibujo.
    /// Lo llama `dock_fit.rs` al recolocar la ventana.
    pub(crate) fn forget(&mut self) {
        self.scene = None;
    }
}

/// Dibuja la escena del dock salvo que ya esté en pantalla.
/// Solo guarda lo pintado si `draw` va bien.
/// Con el diagnóstico cuenta dibujado y saltado, y el primer dibujo real fija
/// el tiempo de arranque; apagado no hace nada más.
pub(crate) fn paint_dock(session: &mut DockSession, scene: &Scene) -> Result<(), Box<dyn Error>> {
    if session.dock_paint.scene.as_ref() == Some(scene) {
        session.frame_stats.note_dock_skipped();
        return Ok(());
    }
    session.renderer.draw(scene)?;
    session.frame_stats.note_dock_drawn();
    session.dock_paint.scene = Some(scene.clone());
    Ok(())
}
