//! Frases de la ventana según el estado, en español.

use dokka_model::{NoteLine, UpdateFailure, UpdateStatus, Version};

/// Tamaño en MB o KB con coma decimal ("8,8 MB").
pub(crate) fn format_size(bytes: u64) -> String {
    const MB: u64 = 1_048_576;
    const KB: u64 = 1024;
    if bytes >= MB {
        let whole = bytes / MB;
        let tenth = bytes % MB * 10 / MB;
        format!("{whole},{tenth} MB")
    } else if bytes >= KB {
        let whole = bytes / KB;
        let tenth = bytes % KB * 10 / KB;
        format!("{whole},{tenth} KB")
    } else {
        format!("{bytes} B")
    }
}

/// Recorta a `max` letras con "…" para no salirse de la tarjeta.
pub(crate) fn truncate(text: &str, max: usize) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max {
        return text.to_owned();
    }
    let end = max.saturating_sub(1);
    let mut cut: String = chars[..end].iter().collect();
    cut.push('…');
    cut
}

/// Título grande según el estado.
pub(crate) fn title(status: &UpdateStatus) -> String {
    match status {
        UpdateStatus::Idle | UpdateStatus::Checking => "Buscando actualizaciones…".to_owned(),
        UpdateStatus::UpToDate => "Dokka está al día".to_owned(),
        UpdateStatus::Available(release) => {
            if release.is_test {
                format!("Dokka {} de prueba", release.version)
            } else {
                format!("Dokka {} está disponible", release.version)
            }
        }
        UpdateStatus::Downloading { release, .. } => {
            format!("Descargando Dokka {}", release.version)
        }
        UpdateStatus::Installing(_) => "Instalando".to_owned(),
        UpdateStatus::Failed { .. } => "No se pudo actualizar".to_owned(),
    }
}

/// Subtítulo bajo el título, vacío cuando no hay nada que decir.
pub(crate) fn subtitle(status: &UpdateStatus, current: Version) -> String {
    match status {
        UpdateStatus::Available(release) => {
            format!("Tienes la {current} · {}", format_size(release.size_bytes))
        }
        UpdateStatus::Downloading { release, received } => format!(
            "{} de {}",
            format_size(*received),
            format_size(release.size_bytes)
        ),
        UpdateStatus::UpToDate => format!("Tienes la versión {current}, la más reciente."),
        UpdateStatus::Failed { .. } => String::new(),
        UpdateStatus::Idle | UpdateStatus::Checking | UpdateStatus::Installing(_) => String::new(),
    }
}

/// Aviso a la izquierda del pie, vacío cuando no hay.
pub(crate) fn hint(status: &UpdateStatus) -> &'static str {
    match status {
        UpdateStatus::Available(release) if !release.is_test => "Se abrirá de nuevo al terminar",
        UpdateStatus::Downloading { .. } => "Puedes seguir usando tu PC",
        UpdateStatus::Available(_)
        | UpdateStatus::Idle
        | UpdateStatus::Checking
        | UpdateStatus::Installing(_)
        | UpdateStatus::UpToDate
        | UpdateStatus::Failed { .. } => "",
    }
}

/// Botón principal del pie, si el estado tiene.
pub(crate) fn primary_label(status: &UpdateStatus) -> Option<&'static str> {
    match status {
        UpdateStatus::Available(release) => {
            if release.is_test {
                Some("Probar ahora")
            } else {
                Some("Actualizar ahora")
            }
        }
        UpdateStatus::Downloading { .. } => Some("Cancelar"),
        UpdateStatus::UpToDate => Some("Listo"),
        UpdateStatus::Failed { .. } => Some("Reintentar"),
        UpdateStatus::Idle | UpdateStatus::Checking | UpdateStatus::Installing(_) => None,
    }
}

/// Botón secundario del pie, si el estado tiene.
pub(crate) fn secondary_label(status: &UpdateStatus) -> Option<&'static str> {
    match status {
        UpdateStatus::Available(release) => {
            if release.is_test {
                Some("Omitir")
            } else {
                Some("Más tarde")
            }
        }
        UpdateStatus::Failed { .. } => Some("Cerrar"),
        UpdateStatus::Idle
        | UpdateStatus::Checking
        | UpdateStatus::UpToDate
        | UpdateStatus::Downloading { .. }
        | UpdateStatus::Installing(_) => None,
    }
}

/// Motivo del fallo en una línea.
pub(crate) fn failure_reason(failure: &UpdateFailure) -> String {
    match failure {
        UpdateFailure::Network => "No hay conexión a la red.".to_owned(),
        UpdateFailure::Signature => "La descarga no pasó la comprobación de seguridad.".to_owned(),
        UpdateFailure::PermissionDenied => "No se aceptó el permiso para instalar.".to_owned(),
        UpdateFailure::Other(detail) => {
            if detail.trim().is_empty() {
                "Algo salió mal.".to_owned()
            } else {
                // Va centrado a 13: se recorta para no salirse de la ventana.
                truncate(detail, 64)
            }
        }
    }
}

/// Aviso dentro de la tarjeta cuando la versión es de prueba.
pub(crate) fn test_warning() -> &'static str {
    "Puede tener fallos. La ves porque activaste las versiones de prueba en Preferencias."
}

/// Líneas del centro al instalar.
pub(crate) fn installing_lines() -> [&'static str; 2] {
    [
        "Firma comprobada. Si Windows pide permiso, acéptalo.",
        "Dokka se cerrará y volverá a abrirse solo.",
    ]
}

/// Altura que ocupan las novedades sin recortar, en lógicas.
pub(crate) fn notes_height(notes: &[NoteLine], line: f32, section_gap: f32, title_gap: f32) -> f32 {
    let mut height = 0.0;
    let mut started = false;
    for note in notes {
        match note {
            NoteLine::Heading(_) => {
                if started {
                    height += section_gap;
                }
                height += line + title_gap;
                started = true;
            }
            NoteLine::Text(_) | NoteLine::Item(_) => {
                height += line;
            }
        }
    }
    height
}
