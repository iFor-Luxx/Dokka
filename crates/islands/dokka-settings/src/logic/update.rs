//! Geometría del apartado "Actualización de Dokka": estado, hábitos,
//! búsqueda y desinstalar.
//!
//! Arriba la tarjeta de estado ("Dokka X" con su situación y la píldora
//! "Ver" si hay versión nueva), luego la tarjeta de hábitos con dos filas
//! (título con su nota y su interruptor), luego la fila "Buscar ahora" con
//! su nota y, separada abajo, la fila de desinstalar con su nota cuando no
//! está instalado. El golpe y el dibujo usan los mismos bordes.

use dokka_components::switch::switch_touch;
use dokka_model::UpdateStatus;
use dokka_scene::Rect;
use dokka_theme::settings as measures;

use super::content::content_row;

/// Posiciones de cada tramo del apartado con el desplazamiento aplicado.
pub(crate) struct UpdateLayout {
    pub(crate) status: f32,
    pub(crate) switches: f32,
    pub(crate) check: f32,
    pub(crate) footnote: f32,
    pub(crate) uninstall: f32,
    pub(crate) height: f32,
}

/// Calcula dónde empieza cada tramo.
pub(crate) fn update_layout(scroll: f32) -> UpdateLayout {
    let status = measures::CONTENT_TOP - scroll;
    let switches = status + measures::UPDATE_STATUS_ROW_HEIGHT + measures::GROUP_GAP;
    let check = switches + 2.0 * measures::UPDATE_SWITCH_ROW_HEIGHT + measures::GROUP_GAP;
    let footnote = check + measures::UPDATE_CHECK_ROW_HEIGHT + measures::GROUP_GAP;
    let uninstall = footnote + measures::UPDATE_FOOTNOTE_HEIGHT + measures::GROUP_GAP;
    let height = uninstall
        + measures::UNINSTALL_ROW_HEIGHT
        + measures::UNINSTALL_NOTE_GAP
        + measures::UNINSTALL_NOTE_HEIGHT
        + measures::GROUP_GAP;
    UpdateLayout {
        status,
        switches,
        check,
        footnote,
        uninstall,
        height,
    }
}

/// Altura total del contenido, sin recortar.
pub(crate) fn update_content_height() -> f32 {
    update_layout(0.0).height
}

/// Título de la tarjeta de estado: "Dokka X" o solo "Dokka".
pub(crate) fn update_title(version: Option<&str>) -> String {
    match version {
        Some(version) => format!("Dokka {version}"),
        None => "Dokka".to_owned(),
    }
}

/// Situación que muestra la tarjeta de estado.
pub(crate) fn update_status_line(status: &UpdateStatus) -> String {
    match status {
        UpdateStatus::Idle | UpdateStatus::Checking => "Buscando…".to_owned(),
        UpdateStatus::UpToDate => "Al día".to_owned(),
        UpdateStatus::Available(release) => {
            format!("Hay una versión nueva: {}", release.version)
        }
        UpdateStatus::Downloading { release, received } => {
            format!(
                "Descargando… {} %",
                download_percent(release.size_bytes, *received)
            )
        }
        UpdateStatus::Installing(_) => "Instalando…".to_owned(),
        UpdateStatus::Failed { .. } => "No se pudo buscar".to_owned(),
    }
}

/// Tanto por ciento descargado, de 0 a 100 y sin fallar.
fn download_percent(size_bytes: u64, received: u64) -> u64 {
    if size_bytes == 0 {
        return 0;
    }
    (received.saturating_mul(100) / size_bytes).min(100)
}

/// `true` si hay versión nueva y la píldora "Ver" responde.
pub(crate) fn has_update(status: &UpdateStatus) -> bool {
    matches!(status, UpdateStatus::Available(_))
}

/// Alturas de las filas de la tarjeta de hábitos.
fn switch_heights() -> [f32; 2] {
    [
        measures::UPDATE_SWITCH_ROW_HEIGHT,
        measures::UPDATE_SWITCH_ROW_HEIGHT,
    ]
}

/// Fila `index` (0 buscar solo, 1 de prueba) de los hábitos.
fn switch_row(switches_top: f32, index: usize, width: f32) -> Rect {
    let heights = switch_heights();
    content_row(switches_top, &heights, index, width)
}

/// Zona de toque del interruptor `index` de los hábitos.
fn switch_touch_at(switches_top: f32, index: usize, width: f32) -> Rect {
    switch_touch(switch_row(switches_top, index, width))
}

/// Rectángulo de la píldora "Ver", a la derecha de la tarjeta de estado.
pub(crate) fn update_view_rect(scroll: f32, width: f32) -> Rect {
    let top = update_layout(scroll).status;
    Rect {
        x: measures::CONTENT_LEFT + width - measures::CONTENT_PADDING - measures::UPDATE_VIEW_WIDTH,
        y: top + (measures::UPDATE_STATUS_ROW_HEIGHT - measures::UPDATE_VIEW_HEIGHT) / 2.0,
        width: measures::UPDATE_VIEW_WIDTH,
        height: measures::UPDATE_VIEW_HEIGHT,
    }
}

/// Interruptor de hábitos bajo el punto (0 buscar solo, 1 de prueba).
pub(crate) fn update_switch_at(
    general: crate::general::GeneralPage,
    width: f32,
    scroll: f32,
    x: f32,
    y: f32,
) -> Option<usize> {
    use crate::general::GeneralPage as Page;
    if general != Page::Update {
        return None;
    }
    let layout = update_layout(scroll);
    (0..2).find(|index| in_touch(&switch_touch_at(layout.switches, *index, width), x, y))
}

/// Píldora "Ver" bajo el punto, si hay versión nueva.
pub(crate) fn update_view_at(
    general: crate::general::GeneralPage,
    status: &UpdateStatus,
    width: f32,
    scroll: f32,
    x: f32,
    y: f32,
) -> Option<()> {
    use crate::general::GeneralPage as Page;
    if general != Page::Update || !has_update(status) {
        return None;
    }
    in_touch(&update_view_rect(scroll, width), x, y).then_some(())
}

/// Fila "Buscar ahora" bajo el punto.
pub(crate) fn update_check_at(
    general: crate::general::GeneralPage,
    width: f32,
    scroll: f32,
    x: f32,
    y: f32,
) -> Option<()> {
    use crate::general::GeneralPage as Page;
    if general != Page::Update {
        return None;
    }
    let layout = update_layout(scroll);
    let bounds = Rect {
        x: measures::CONTENT_LEFT,
        y: layout.check,
        width,
        height: measures::UPDATE_CHECK_ROW_HEIGHT,
    };
    in_touch(&bounds, x, y).then_some(())
}

/// `true` si el punto cae en algún control del apartado (para no arrastrar
/// la ventana desde ahí): interruptores, píldora, búsqueda y desinstalar.
pub(crate) fn update_control_at(width: f32, scroll: f32, x: f32, y: f32) -> bool {
    let layout = update_layout(scroll);
    (0..2).any(|index| in_touch(&switch_touch_at(layout.switches, index, width), x, y))
        || in_touch(&update_view_rect(scroll, width), x, y)
        || in_touch(
            &Rect {
                x: measures::CONTENT_LEFT,
                y: layout.check,
                width,
                height: measures::UPDATE_CHECK_ROW_HEIGHT,
            },
            x,
            y,
        )
        || super::uninstall::uninstall_control_at(width, scroll, x, y)
}

fn in_touch(touch: &Rect, x: f32, y: f32) -> bool {
    (touch.x..touch.x + touch.width).contains(&x) && (touch.y..touch.y + touch.height).contains(&y)
}
