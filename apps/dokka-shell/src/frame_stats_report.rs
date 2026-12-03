//! Resumen escrito de una racha de fotogramas: totales y por etiqueta.
//!
//! Parte de la herramienta temporal `frame_stats`: construye el texto y lo
//! añade al final del fichero. No mide nada: ordena copias al escribir,
//! nunca por fotograma. Los errores al escribir se ignoran en silencio.
//! También escribe el resumen de reposo (eventos que no son `Frame`),
//! arranque y dibujos del dock.

use std::time::{SystemTime, UNIX_EPOCH};

use crate::frame_stats::{
    Sample, TAG_CONTROL, TAG_DOCK, TAG_HIDE, TAG_LAUNCHPAD, TAG_PREVIEWS, TAG_UPDATE,
};
use crate::frame_stats_events::EventStats;
use crate::frame_stats_startup::StartupStats;

/// Etiquetas en el orden del resumen, con su nombre de fichero.
const LABELS: [(&str, u8); 6] = [
    ("dock_entrada", TAG_DOCK),
    ("auto_ocultado", TAG_HIDE),
    ("launchpad", TAG_LAUNCHPAD),
    ("previstas", TAG_PREVIEWS),
    ("centro_salida", TAG_CONTROL),
    ("actualizacion", TAG_UPDATE),
];

/// Añade el resumen de la racha al final del fichero.
pub(crate) fn append_report(samples: &[Sample]) {
    append_text(&build(samples));
}

/// Añade el resumen de reposo, arranque y dibujo al final del fichero.
pub(crate) fn append_idle_report(events: &EventStats, startup: &StartupStats, elapsed_secs: f32) {
    let mut out = String::new();
    out.push_str(&format!(
        "hora_unix={} reposo: desde_arranque_s={:.1}\n",
        now_stamp(),
        elapsed_secs
    ));
    out.push_str(&events.summary_text(elapsed_secs));
    out.push_str(&startup.summary_text());
    append_text(&out);
}

/// Texto del resumen: cabecera con la hora, total y desglose por etiqueta.
fn build(samples: &[Sample]) -> String {
    let mut periods = Vec::new();
    let mut logics = Vec::new();
    let mut draws = Vec::new();
    let mut totals = Vec::new();
    for sample in samples {
        push_sample(&mut periods, &mut logics, &mut draws, &mut totals, sample);
    }
    let mut out = String::new();
    out.push_str(&format!(
        "hora_unix={} racha: fotogramas={} (con_periodo={})\n",
        now_stamp(),
        samples.len(),
        periods.len()
    ));
    summarize("total", &periods, &logics, &draws, &totals, &mut out);
    for (name, mask) in LABELS {
        let mut tagged_periods = Vec::new();
        let mut tagged_logics = Vec::new();
        let mut tagged_draws = Vec::new();
        let mut tagged_totals = Vec::new();
        for sample in samples {
            if sample.tags & mask == 0 {
                continue;
            }
            push_sample(
                &mut tagged_periods,
                &mut tagged_logics,
                &mut tagged_draws,
                &mut tagged_totals,
                sample,
            );
        }
        summarize(
            name,
            &tagged_periods,
            &tagged_logics,
            &tagged_draws,
            &tagged_totals,
            &mut out,
        );
    }
    out
}

/// Reparte una muestra en sus cuatro series; el periodo falta en el primer
/// fotograma de la racha.
fn push_sample(
    periods: &mut Vec<f32>,
    logics: &mut Vec<f32>,
    draws: &mut Vec<f32>,
    totals: &mut Vec<f32>,
    sample: &Sample,
) {
    if let Some(period) = sample.period {
        periods.push(period);
    }
    logics.push(sample.logic);
    draws.push(sample.draw);
    totals.push(sample.total);
}

/// Una línea del resumen en ms: periodo (con mediana), lógica, dibujado y
/// total, más tirones (periodo que pasa de 1,5 veces la mediana).
fn summarize(
    name: &str,
    periods: &[f32],
    logics: &[f32],
    draws: &[f32],
    totals: &[f32],
    out: &mut String,
) {
    let mut ordered_periods = periods.to_vec();
    ordered_periods.sort_unstable_by(|a, b| a.total_cmp(b));
    let mut ordered_logics = logics.to_vec();
    ordered_logics.sort_unstable_by(|a, b| a.total_cmp(b));
    let mut ordered_draws = draws.to_vec();
    ordered_draws.sort_unstable_by(|a, b| a.total_cmp(b));
    let mut ordered_totals = totals.to_vec();
    ordered_totals.sort_unstable_by(|a, b| a.total_cmp(b));
    let median = percentile(&ordered_periods, 0.5);
    let mut jank = 0usize;
    if median > 0.0 {
        let limit = median * 1.5;
        for &period in periods {
            if period > limit {
                jank += 1;
            }
        }
    }
    out.push_str(&format!(
        "  {name}: n={} periodo_ms medio={:.2} p50={:.2} p95={:.2} p99={:.2} max={:.2} | logica_ms medio={:.2} p95={:.2} p99={:.2} max={:.2} | dibujado_ms medio={:.2} p95={:.2} p99={:.2} max={:.2} | total_ms medio={:.2} p95={:.2} p99={:.2} max={:.2} | tirones={}\n",
        totals.len(),
        mean(periods) * 1000.0,
        percentile(&ordered_periods, 0.5) * 1000.0,
        percentile(&ordered_periods, 0.95) * 1000.0,
        percentile(&ordered_periods, 0.99) * 1000.0,
        percentile(&ordered_periods, 1.0) * 1000.0,
        mean(logics) * 1000.0,
        percentile(&ordered_logics, 0.95) * 1000.0,
        percentile(&ordered_logics, 0.99) * 1000.0,
        percentile(&ordered_logics, 1.0) * 1000.0,
        mean(draws) * 1000.0,
        percentile(&ordered_draws, 0.95) * 1000.0,
        percentile(&ordered_draws, 0.99) * 1000.0,
        percentile(&ordered_draws, 1.0) * 1000.0,
        mean(totals) * 1000.0,
        percentile(&ordered_totals, 0.95) * 1000.0,
        percentile(&ordered_totals, 0.99) * 1000.0,
        percentile(&ordered_totals, 1.0) * 1000.0,
        jank,
    ));
}

/// Media en segundos; vacía da 0 para no ensuciar el resumen.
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
    if let Some(&value) = sorted.get(index) {
        value
    } else {
        0.0
    }
}

/// Segundos Unix para fechar el resumen; si falla el reloj, 0.
fn now_stamp() -> u64 {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(span) => span.as_secs(),
        Err(_) => 0,
    }
}

/// Añade el texto al final del fichero; cualquier error se ignora en silencio.
fn append_text(text: &str) {
    let base = match std::env::var("LOCALAPPDATA") {
        Ok(base) if !base.is_empty() => base,
        _ => return,
    };
    let path = std::path::PathBuf::from(base)
        .join("Dokka")
        .join("frame_stats.txt");
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path);
    if let Ok(mut file) = file {
        use std::io::Write as _;
        let _ = writeln!(file, "{text}");
    }
}
