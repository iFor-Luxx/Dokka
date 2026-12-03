//! Eventos que no son `Frame`: cuánto cuesta el reposo.
//!
//! Parte del diagnóstico temporal `frame_stats`. Agrupa lo que ya llega por
//! `handle_event` en cuatro cajones (Tick, Refresh, puntero y otros) y guarda
//! por cada uno cuántos hubo y cuánto tardó atenderlos. Las muestras se acotan
//! como las rachas de fotogramas; el conteo total no se acota. Sin
//! `DOKKA_FRAME_STATS=1` no reserva ni mide: cada método sale con un `if`.

use dokka_win_surface::SurfaceEvent;

/// `Tick` de cada segundo.
pub(crate) const KIND_TICK: usize = 0;
/// Avisos de Windows (`Refresh`).
pub(crate) const KIND_REFRESH: usize = 1;
/// Presencia del puntero: movimientos y salidas en dock, barra, Launchpad,
/// Preferencias y actualización.
pub(crate) const KIND_POINTER: usize = 2;
/// Todo lo demás (clics, teclas, rueda, menús, `CursorCheck`, ...).
pub(crate) const KIND_OTHER: usize = 3;

/// Grupos en el orden del informe, con su nombre de fichero.
pub(crate) const GROUPS: [(&str, usize); 4] = [
    ("tick", KIND_TICK),
    ("refresh", KIND_REFRESH),
    ("puntero", KIND_POINTER),
    ("otros", KIND_OTHER),
];

/// Tope de muestras por grupo: el mismo que las rachas de fotogramas.
const MAX_SAMPLES: usize = 2048;

/// Dice a qué cajón va cada evento que no es `Frame`.
pub(crate) fn classify(event: &SurfaceEvent) -> usize {
    match event {
        SurfaceEvent::Tick => KIND_TICK,
        SurfaceEvent::Refresh => KIND_REFRESH,
        SurfaceEvent::PointerMoved { .. }
        | SurfaceEvent::PointerLeft
        | SurfaceEvent::MenubarMoved { .. }
        | SurfaceEvent::MenubarLeft
        | SurfaceEvent::LaunchpadMoved { .. }
        | SurfaceEvent::LaunchpadLeft
        | SurfaceEvent::SettingsMoved { .. }
        | SurfaceEvent::SettingsLeft
        | SurfaceEvent::UpdateMoved { .. }
        | SurfaceEvent::UpdateLeft => KIND_POINTER,
        _ => KIND_OTHER,
    }
}

/// Conteos y duraciones por grupo. Vive en `FrameStats`, nada global.
pub(crate) struct EventStats {
    enabled: bool,
    counts: [u64; 4],
    samples: [Vec<f32>; 4],
}

impl EventStats {
    /// Con el diagnóstico apagado no reserva nada.
    pub(crate) fn new(enabled: bool) -> Self {
        if enabled {
            Self {
                enabled: true,
                counts: [0; 4],
                samples: [
                    Vec::with_capacity(MAX_SAMPLES),
                    Vec::with_capacity(MAX_SAMPLES),
                    Vec::with_capacity(MAX_SAMPLES),
                    Vec::with_capacity(MAX_SAMPLES),
                ],
            }
        } else {
            Self {
                enabled: false,
                counts: [0; 4],
                samples: [Vec::new(), Vec::new(), Vec::new(), Vec::new()],
            }
        }
    }

    /// Anota un evento ya atendido con lo que tardó en segundos.
    pub(crate) fn record(&mut self, kind: usize, secs: f32) {
        if !self.enabled {
            return;
        }
        if let Some(count) = self.counts.get_mut(kind) {
            *count += 1;
        }
        if let Some(samples) = self.samples.get_mut(kind)
            && samples.len() < MAX_SAMPLES
        {
            samples.push(secs);
        }
    }

    /// Texto del informe: por grupo, cuántos, media/p95/máx y por segundo.
    pub(crate) fn summary_text(&self, elapsed_secs: f32) -> String {
        let mut out = String::new();
        for (name, kind) in GROUPS {
            let count = self.counts.get(kind).copied().unwrap_or(0);
            let empty: Vec<f32> = Vec::new();
            let samples = self.samples.get(kind).unwrap_or(&empty);
            let mut ordered = samples.to_vec();
            ordered.sort_unstable_by(|a, b| a.total_cmp(b));
            let per_sec = if elapsed_secs > 0.0 {
                count as f32 / elapsed_secs
            } else {
                0.0
            };
            out.push_str(&format!(
                "  {name}: n={count} medio_ms={:.2} p95_ms={:.2} max_ms={:.2} por_s={:.2}\n",
                mean(&ordered) * 1000.0,
                percentile(&ordered, 0.95) * 1000.0,
                percentile(&ordered, 1.0) * 1000.0,
                per_sec,
            ));
        }
        out
    }
}

/// Media en segundos; vacía da 0 para no ensuciar el informe.
fn mean(values: &[f32]) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    let mut sum = 0.0f32;
    for &value in values {
        sum += value;
    }
    sum / values.len() as f32
}

/// Percentil sobre valores ya ordenados; vacío da 0.
fn percentile(sorted: &[f32], ratio: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let rank = (ratio * sorted.len() as f32).ceil() as usize;
    let index = rank.saturating_sub(1).min(sorted.len() - 1);
    sorted.get(index).copied().unwrap_or(0.0)
}
