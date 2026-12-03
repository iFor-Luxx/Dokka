//! Arranque y dibujos del dock: cuándo arranca y cuánto se ahorra.
//!
//! Parte del diagnóstico temporal `frame_stats`. Guarda el instante inicial de
//! `main`, los milisegundos hasta terminar el primer dibujo real del dock y
//! cuántas veces se dibujó o se saltó por no cambiar (como `dock_paint`).
//! Sin `DOKKA_FRAME_STATS=1` no reserva ni mide: cada método sale con un `if`.

use std::time::Instant;

/// Estado de arranque y dibujo. Vive en `FrameStats`, nada global.
pub(crate) struct StartupStats {
    enabled: bool,
    boot: Option<Instant>,
    first_paint_secs: Option<f32>,
    drawn: u64,
    skipped: u64,
}

impl StartupStats {
    /// Con el diagnóstico apagado no reserva ni toma el tiempo.
    pub(crate) fn new(enabled: bool) -> Self {
        Self {
            enabled,
            boot: if enabled { Some(Instant::now()) } else { None },
            first_paint_secs: None,
            drawn: 0,
            skipped: 0,
        }
    }

    /// Guarda el inicio de `main`; se queda con el más temprano por si llega
    /// después del que tomó `new` al crear la sesión.
    pub(crate) fn note_boot(&mut self, start: Instant) {
        if !self.enabled {
            return;
        }
        match self.boot {
            Some(known) if known <= start => {}
            _ => self.boot = Some(start),
        }
    }

    /// Un dibujo real terminado: cuenta y fija el tiempo de arranque una vez.
    pub(crate) fn note_drawn(&mut self) {
        if !self.enabled {
            return;
        }
        self.drawn += 1;
        if self.first_paint_secs.is_none()
            && let Some(boot) = self.boot
        {
            self.first_paint_secs = Some(boot.elapsed().as_secs_f32());
        }
    }

    /// Un repintado saltado por no cambiar la escena.
    pub(crate) fn note_skipped(&mut self) {
        if !self.enabled {
            return;
        }
        self.skipped += 1;
    }

    /// Segundos desde el inicio de `main`; 0 si aún no se sabe.
    pub(crate) fn elapsed_secs(&self) -> f32 {
        if !self.enabled {
            return 0.0;
        }
        self.boot
            .map(|boot| boot.elapsed().as_secs_f32())
            .unwrap_or(0.0)
    }

    /// Texto del informe: arranque pendiente o en ms, más dibujado/saltado.
    pub(crate) fn summary_text(&self) -> String {
        let mut out = String::new();
        match self.first_paint_secs {
            Some(secs) => out.push_str(&format!(
                "  arranque: inicio_main_hasta_primer_dibujo_ms={:.1}\n",
                secs * 1000.0
            )),
            None => out.push_str("  arranque: inicio_main_hasta_primer_dibujo_ms=pendiente\n"),
        }
        out.push_str(&format!(
            "  dibujo: dock_dibujado={} dock_saltado={}\n",
            self.drawn, self.skipped
        ));
        out
    }
}
