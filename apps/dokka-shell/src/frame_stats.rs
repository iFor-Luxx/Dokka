//! Diagnóstico temporal de fotogramas: mide dónde se pierde el tiempo.
//!
//! Herramienta provisional para investigar tirones, sin cambiar nada
//! visible. Solo mide con `DOKKA_FRAME_STATS=1`: cada `Frame` guarda su
//! periodo (tiempo real entre inicios), su lógica (lo que tarda
//! `handle_frame`), su dibujado (el `render_and_watch` posterior) y el total,
//! etiquetado con qué animaba. Al cerrar la racha (o cada 5 s si sigue)
//! añade un resumen al final de `%LOCALAPPDATA%\Dokka\frame_stats.txt`.
//! Además mide el reposo (eventos que no son `Frame` por grupo), cuántas
//! veces se dibujó o se saltó el dock y el arranque hasta el primer dibujo;
//! en reposo escribe como mucho cada 5 s con los eventos que ya llegan.
//! La memoria del proceso no se mide: requeriría `unsafe` o tocar `platform`.
//! Sin la variable no hace nada: cada método sale con un `if` y no reserva
//! memoria. Nunca tira Dokka: los errores al escribir se ignoran en silencio
//! y no bloquea el hilo: solo escribe al cerrar la racha o cada 5 s.

use std::time::Instant;

use dokka_win_surface::SurfaceEvent;

use crate::frame_stats_events::EventStats;
use crate::frame_stats_startup::StartupStats;

/// Lupa, saltos y entrada: todo lo del dock salvo el auto-ocultado.
pub(crate) const TAG_DOCK: u8 = 1 << 0;
/// El auto-ocultado mueve la ventana mientras anima.
pub(crate) const TAG_HIDE: u8 = 1 << 1;
/// Launchpad abierto (moviéndose o con zoom).
pub(crate) const TAG_LAUNCHPAD: u8 = 1 << 2;
/// Vistas previas con panel o esperando a abrir.
pub(crate) const TAG_PREVIEWS: u8 = 1 << 3;
/// Salida del Centro de control hacia su icono.
pub(crate) const TAG_CONTROL: u8 = 1 << 4;
/// Ventana de actualización animando su alto.
pub(crate) const TAG_UPDATE: u8 = 1 << 5;

/// Tope de memoria por racha: unas decenas de segundos a 60 Hz.
const MAX_SAMPLES: usize = 2048;
/// Cada cuánto se escribe mientras la racha sigue viva.
const FLUSH_SECS: u64 = 5;
/// Cada cuánto se escribe en reposo como mucho, con los eventos que ya llegan.
const IDLE_FLUSH_SECS: u64 = 5;

/// Un fotograma: periodo entre inicios (`None` en el primero de la racha),
/// lógica, dibujado y total en segundos, más qué animaba (varias a la vez).
pub(crate) struct Sample {
    pub(crate) period: Option<f32>,
    pub(crate) logic: f32,
    pub(crate) draw: f32,
    pub(crate) total: f32,
    pub(crate) tags: u8,
}

/// Estado propio del shell: vive en `DockSession`, nada global mutable.
pub(crate) struct FrameStats {
    enabled: bool,
    last_start: Option<Instant>,
    pending_start: Option<Instant>,
    pending_period: Option<f32>,
    logic_end: Option<Instant>,
    pending_tags: u8,
    last_flush: Option<Instant>,
    samples: Vec<Sample>,
    events: EventStats,
    startup: StartupStats,
    idle_last_flush: Option<Instant>,
    idle_pending: u64,
}

impl FrameStats {
    /// Lee la variable una sola vez: si no es `1`, queda apagado sin reservas.
    pub(crate) fn new() -> Self {
        let enabled = match std::env::var("DOKKA_FRAME_STATS") {
            Ok(value) => value == "1",
            Err(_) => false,
        };
        if enabled {
            Self {
                enabled: true,
                last_start: None,
                pending_start: None,
                pending_period: None,
                logic_end: None,
                pending_tags: 0,
                last_flush: None,
                samples: Vec::with_capacity(MAX_SAMPLES),
                events: EventStats::new(true),
                startup: StartupStats::new(true),
                idle_last_flush: None,
                idle_pending: 0,
            }
        } else {
            Self::disabled()
        }
    }

    /// Apagado: sin reservas y cada método sale con un `if`.
    pub(crate) fn disabled() -> Self {
        Self {
            enabled: false,
            last_start: None,
            pending_start: None,
            pending_period: None,
            logic_end: None,
            pending_tags: 0,
            last_flush: None,
            samples: Vec::new(),
            events: EventStats::new(false),
            startup: StartupStats::new(false),
            idle_last_flush: None,
            idle_pending: 0,
        }
    }

    pub(crate) fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Marca el inicio del `Frame`: sirve para el periodo y el total.
    pub(crate) fn begin_frame(&mut self) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        self.pending_period = self
            .last_start
            .map(|prev| now.duration_since(prev).as_secs_f32());
        self.pending_start = Some(now);
        self.logic_end = None;
        self.pending_tags = 0;
        if self.last_flush.is_none() {
            self.last_flush = Some(now);
        }
    }

    /// Marca el fin de la lógica con sus etiquetas; el dibujado sigue después.
    pub(crate) fn end_logic(&mut self, tags: u8) {
        if !self.enabled {
            return;
        }
        if self.pending_start.is_none() {
            return;
        }
        self.logic_end = Some(Instant::now());
        self.pending_tags = tags;
    }

    /// Cierra el `Frame` tras dibujar: anota dibujado y guarda la muestra.
    /// Sin fin de lógica (salida temprana) no guarda muestra pero mantiene
    /// el encadenado del periodo para el siguiente fotograma.
    pub(crate) fn end_frame(&mut self) {
        if !self.enabled {
            return;
        }
        let now = Instant::now();
        let start = self.pending_start.take();
        let mid = self.logic_end.take();
        let period = self.pending_period.take();
        if let Some(start) = start {
            self.last_start = Some(start);
            if let Some(mid) = mid {
                let sample = Sample {
                    period,
                    logic: mid.duration_since(start).as_secs_f32(),
                    draw: now.duration_since(mid).as_secs_f32(),
                    total: now.duration_since(start).as_secs_f32(),
                    tags: self.pending_tags,
                };
                if self.samples.len() < MAX_SAMPLES {
                    self.samples.push(sample);
                }
            }
        }
        self.pending_tags = 0;
        if let Some(flushed) = self.last_flush
            && flushed.elapsed().as_secs() >= FLUSH_SECS
        {
            self.flush();
            self.last_flush = Some(Instant::now());
        }
    }

    /// La racha termina cuando ya no se piden fotogramas: resume y limpia.
    /// Deja todo cerrado aunque el último fotograma saliera antes de tiempo.
    pub(crate) fn finish_streak(&mut self) {
        if !self.enabled {
            return;
        }
        self.flush();
        self.last_start = None;
        self.pending_start = None;
        self.pending_period = None;
        self.logic_end = None;
        self.pending_tags = 0;
        self.last_flush = None;
    }

    /// Guarda el inicio de `main` para el arranque y el por segundo.
    pub(crate) fn note_boot(&mut self, start: Instant) {
        if !self.enabled {
            return;
        }
        self.startup.note_boot(start);
    }

    /// Anota un evento que no es `Frame` con lo que tardó, y escribe en reposo
    /// como mucho cada pocos segundos con los eventos que ya llegan.
    pub(crate) fn record_event(&mut self, event: &SurfaceEvent, secs: f32) {
        if !self.enabled {
            return;
        }
        let kind = crate::frame_stats_events::classify(event);
        self.events.record(kind, secs);
        self.idle_pending += 1;
        self.maybe_idle_flush();
    }

    /// Un dibujo real del dock terminado.
    pub(crate) fn note_dock_drawn(&mut self) {
        if !self.enabled {
            return;
        }
        self.startup.note_drawn();
    }

    /// Un repintado del dock saltado por no cambiar.
    pub(crate) fn note_dock_skipped(&mut self) {
        if !self.enabled {
            return;
        }
        self.startup.note_skipped();
    }

    /// Escribe reposo, arranque y dibujo si pasó la cadencia y hay novedades.
    /// Sin temporizadores: la llama quien ya atiende el evento.
    fn maybe_idle_flush(&mut self) {
        if self.idle_pending == 0 {
            return;
        }
        let now = Instant::now();
        if let Some(last) = self.idle_last_flush
            && last.elapsed().as_secs() < IDLE_FLUSH_SECS
        {
            return;
        }
        let elapsed = self.startup.elapsed_secs();
        crate::frame_stats_report::append_idle_report(&self.events, &self.startup, elapsed);
        self.idle_pending = 0;
        self.idle_last_flush = Some(now);
    }

    /// Escribe lo acumulado y limpia, sin pedir nada a quien llama.
    fn flush(&mut self) {
        if self.samples.is_empty() {
            return;
        }
        crate::frame_stats_report::append_report(&self.samples);
        self.samples.clear();
    }
}
