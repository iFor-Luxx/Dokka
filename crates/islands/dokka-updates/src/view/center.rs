//! Estados centrados: buscando, descargando, instalando, al día y error.

use dokka_model::{UpdateFailure, UpdateStatus};
use dokka_scene::{Icon, IconImage, Scene, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use super::super::state::UpdateWindow;
use super::super::texts::{failure_reason, installing_lines, subtitle, title};
use super::chrome::{app_icon, bar_panels, base_scene, traffic};
use super::footer::footer;

/// Marca de "en curso" de la instalación: la maqueta la deja casi llena.
const INSTALLING_FRACTION: f32 = 0.8;

/// Escena centrada según el estado.
pub(super) fn scene(theme: &Theme, window: &UpdateWindow) -> Scene {
    let mut scene = base_scene(theme, window.layout_height());
    scene.icons.extend(traffic(theme, window));
    match window.status() {
        UpdateStatus::Idle | UpdateStatus::Checking => checking(theme, window, &mut scene),
        UpdateStatus::Downloading { release, received } => {
            let total = release.size_bytes;
            let done = *received;
            downloading(theme, window, &mut scene, done, total);
        }
        UpdateStatus::Installing(_) => installing(theme, &mut scene),
        UpdateStatus::UpToDate => up_to_date(theme, window, &mut scene),
        UpdateStatus::Failed { failure, .. } => failed(theme, window, &mut scene, failure),
        UpdateStatus::Available(_) => {}
    }
    footer(theme, window, &mut scene);
    scene
}

/// "Buscando actualizaciones…" sin botones: solo se cierra con el semáforo.
fn checking(theme: &Theme, window: &UpdateWindow, scene: &mut Scene) {
    scene.texts.push(Text {
        x: measures::WIDTH / 2.0,
        center_y: window.layout_height() / 2.0,
        content: title(window.status()),
        size: measures::CENTER_TITLE_SIZE,
        is_bold: true,
        color: theme.updates.text,
        align: TextAlign::Center,
    });
}

/// Azulejo grande, título, bajada y barra de descarga.
fn downloading(theme: &Theme, window: &UpdateWindow, scene: &mut Scene, done: u64, total: u64) {
    scene.icons.push(app_icon(
        theme,
        (measures::WIDTH - measures::BADGE_SIDE) / 2.0,
        measures::BADGE_TOP,
        measures::BADGE_SIDE,
        measures::BADGE_RADIUS,
    ));
    let bottom = centered_title(theme, scene, &title(window.status()));
    let bottom = centered_detail(
        theme,
        scene,
        bottom,
        &subtitle(window.status(), window.current()),
    );
    let fraction = if total == 0 {
        0.0
    } else {
        done as f32 / total as f32
    };
    scene.flat_panels.extend(bar_panels(
        theme,
        bottom + measures::BAR_GAP,
        fraction.clamp(0.0, 1.0),
    ));
}

/// Azulejo grande, título y las dos líneas de aviso.
fn installing(theme: &Theme, scene: &mut Scene) {
    scene.icons.push(app_icon(
        theme,
        (measures::WIDTH - measures::BADGE_SIDE) / 2.0,
        measures::BADGE_TOP,
        measures::BADGE_SIDE,
        measures::BADGE_RADIUS,
    ));
    let bottom = centered_title(theme, scene, "Instalando");
    let mut bottom = bottom;
    for line in installing_lines() {
        bottom = centered_detail(theme, scene, bottom, line);
    }
    scene.flat_panels.extend(bar_panels(
        theme,
        bottom + measures::BAR_GAP,
        INSTALLING_FRACTION,
    ));
}

/// Marca verde, título y versión instalada.
fn up_to_date(theme: &Theme, window: &UpdateWindow, scene: &mut Scene) {
    status_icon(theme, scene, true);
    let bottom = centered_title(theme, scene, "Dokka está al día");
    centered_detail(
        theme,
        scene,
        bottom,
        &subtitle(window.status(), window.current()),
    );
}

/// Marca roja, motivo y "No se cambió nada: sigues en la Y".
fn failed(theme: &Theme, window: &UpdateWindow, scene: &mut Scene, failure: &UpdateFailure) {
    status_icon(theme, scene, false);
    let bottom = centered_title(theme, scene, "No se pudo actualizar");
    let bottom = centered_detail(theme, scene, bottom, &failure_reason(failure));
    centered_detail(
        theme,
        scene,
        bottom,
        &format!("No se cambió nada: sigues en la {}.", window.current()),
    );
}

/// Círculo de estado (verde con check o rojo con aviso) centrado.
fn status_icon(theme: &Theme, scene: &mut Scene, ok: bool) {
    let (drawing, placeholder) = if ok {
        (
            dokka_icons::status_ok(theme.updates.ok, theme.updates.app_ink),
            theme.updates.ok,
        )
    } else {
        (
            dokka_icons::status_error(theme.updates.danger, theme.updates.app_ink),
            theme.updates.danger,
        )
    };
    scene.icons.push(Icon {
        x: (measures::WIDTH - measures::STATUS_SIDE) / 2.0,
        y: measures::BADGE_TOP,
        side: measures::STATUS_SIDE,
        image: Some(IconImage::Drawing(std::sync::Arc::new(drawing))),
        placeholder,
        placeholder_radius: 0.0,
    });
}

/// Título centrado bajo la insignia; devuelve su borde inferior.
fn centered_title(theme: &Theme, scene: &mut Scene, content: &str) -> f32 {
    let top = measures::BADGE_TOP + measures::BADGE_SIDE.max(measures::STATUS_SIDE);
    let bottom = top + measures::CENTER_TITLE_GAP + measures::CENTER_TITLE_LINE;
    scene.texts.push(Text {
        x: measures::WIDTH / 2.0,
        center_y: top + measures::CENTER_TITLE_GAP + measures::CENTER_TITLE_LINE / 2.0,
        content: content.to_owned(),
        size: measures::CENTER_TITLE_SIZE,
        is_bold: true,
        color: theme.updates.text,
        align: TextAlign::Center,
    });
    bottom
}

/// Detalle centrado bajo `top`; devuelve su borde inferior.
fn centered_detail(theme: &Theme, scene: &mut Scene, top: f32, content: &str) -> f32 {
    let top = top + measures::CENTER_DETAIL_GAP;
    let bottom = top + measures::CENTER_DETAIL_LINE;
    scene.texts.push(Text {
        x: measures::WIDTH / 2.0,
        center_y: top + measures::CENTER_DETAIL_LINE / 2.0,
        content: content.to_owned(),
        size: measures::CENTER_DETAIL_SIZE,
        is_bold: false,
        color: theme.updates.secondary,
        align: TextAlign::Center,
    });
    bottom
}
