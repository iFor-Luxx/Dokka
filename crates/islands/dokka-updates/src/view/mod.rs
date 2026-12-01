//! Vista de la isla: una `Scene` por estado.

mod available;
mod center;
mod chrome;
mod footer;
mod notes;
mod veil;

use dokka_scene::Scene;
use dokka_theme::{Theme, updates as measures};

use super::state::UpdateWindow;

/// Escena de la ventana: fondo blanco, contenido en su sitio y todo
/// desplazado por el aire de la sombra en este único sitio. Los golpes y el
/// hover usan coordenadas de la ventana exterior; el shell les quita el
/// margen antes de llamar a la isla.
pub fn update_scene(theme: &Theme, window: &UpdateWindow) -> Scene {
    let mut scene = match window.status() {
        dokka_model::UpdateStatus::Available(_) => available::scene(theme, window),
        dokka_model::UpdateStatus::Idle
        | dokka_model::UpdateStatus::Checking
        | dokka_model::UpdateStatus::Downloading { .. }
        | dokka_model::UpdateStatus::Installing(_)
        | dokka_model::UpdateStatus::UpToDate
        | dokka_model::UpdateStatus::Failed { .. } => center::scene(theme, window),
    };
    scene.opacity = 1.0;
    scene.scale = 1.0;
    scene.blur = 0.0;
    let (ox, oy) = measures::content_origin();
    shift_scene(&mut scene, ox, oy + window.content_offset_y());
    scene
}

/// Desplaza toda la escena por el aire de la sombra.
fn shift_scene(scene: &mut Scene, dx: f32, dy: f32) {
    scene.panel.bounds.x += dx;
    scene.panel.bounds.y += dy;
    for panel in scene.panels.iter_mut().chain(scene.flat_panels.iter_mut()) {
        panel.bounds.x += dx;
        panel.bounds.y += dy;
    }
    if let Some(highlight) = &mut scene.highlight {
        highlight.bounds.x += dx;
        highlight.bounds.y += dy;
    }
    for divider in &mut scene.dividers {
        divider.bounds.x += dx;
        divider.bounds.y += dy;
    }
    for cursor in &mut scene.cursors {
        cursor.text_x += dx;
        cursor.max_x += dx;
        cursor.center_y += dy;
    }
    for icon in &mut scene.icons {
        icon.x += dx;
        icon.y += dy;
    }
    for dot in &mut scene.dots {
        dot.x += dx;
        dot.y += dy;
    }
    for text in &mut scene.texts {
        text.x += dx;
        text.center_y += dy;
    }
    if let Some(veil) = &mut scene.header_veil {
        for blur in std::iter::once(&mut veil.blur).chain(veil.extra_blurs.iter_mut()) {
            blur.bounds.x += dx;
            blur.bounds.y += dy;
        }
        for panel in veil.panels.iter_mut().chain(veil.flats.iter_mut()) {
            panel.bounds.x += dx;
            panel.bounds.y += dy;
        }
    }
}
