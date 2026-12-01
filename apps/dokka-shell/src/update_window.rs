//! Ventana blanca de actualización: abrir, mover, dibujar y cerrar.
//!
//! La isla decide y dibuja; aquí solo se conecta con la ventana,
//! como Preferencias: centrada con sombra, arrastrable, rueda para las
//! novedades, Esc cierra y repintar solo si cambió `painted()`.

use std::error::Error;

use dokka_contracts::Updates as _;
use dokka_updates::UpdateAction;
use dokka_win_surface::{Surface, SurfaceEvent};

use crate::dock_session::DockSession;

/// Abre la ventana o la trae al frente. Sin nada conocido, busca.
pub(crate) fn open_or_focus_updates(session: &mut DockSession, surface: &mut Surface) {
    let (status, last) = {
        let Some(updater) = session.updater.as_ref() else {
            return;
        };
        (updater.status(), session.update_last.clone())
    };
    if session.update_window.is_none() {
        return;
    }
    // Sin nada conocido aún, se pide una búsqueda al abrir.
    if matches!(
        status,
        dokka_model::UpdateStatus::Idle | dokka_model::UpdateStatus::Checking
    ) && matches!(
        last,
        dokka_model::UpdateStatus::Idle | dokka_model::UpdateStatus::Checking
    ) && let Some(updater) = session.updater.as_ref()
    {
        updater.check();
    }
    let fresh = {
        let Some(updater) = session.updater.as_ref() else {
            return;
        };
        updater.status()
    };
    if let Some(window) = session.update_window.as_mut() {
        window.set_status(&fresh);
    }
    session.update_last = fresh.clone();
    session.settings.set_update_status(fresh);
    if surface
        .update_place(
            dokka_theme::updates::WIDTH,
            dokka_theme::updates::HEIGHT,
            dokka_theme::updates::SHADOW_MARGIN,
        )
        .is_err()
    {
        return;
    }
    session.update_height = dokka_theme::updates::HEIGHT;
    apply_height(session, surface);
    if surface.update_show().is_err() {
        return;
    }
    session.update_open = true;
}

/// Cierra la ventana; si baja algo, sigue en segundo plano.
pub(crate) fn close_updates(session: &mut DockSession, surface: &mut Surface) {
    session.update_open = false;
    session.update_pressed = false;
    session.update_painted = None;
    surface.update_hide();
}

/// Coordenadas de contenido desde las de ventana (aire de la sombra).
fn to_content(x: f32, y: f32) -> (f32, f32) {
    let margin = dokka_theme::updates::SHADOW_MARGIN;
    (x - margin, y - margin)
}

/// `true` si el punto cae en el contenido.
fn in_content(height: f32, x: f32, y: f32) -> bool {
    let (cx, cy) = to_content(x, y);
    cx >= 0.0 && cy >= 0.0 && cx < dokka_theme::updates::WIDTH && cy < height
}

/// Alto lógico actual de la ventana (el de la isla).
fn window_height(session: &DockSession) -> f32 {
    session
        .update_window
        .as_ref()
        .map_or(dokka_theme::updates::HEIGHT, |window| {
            window.window_height()
        })
}

/// Pone la ventana a su alto actual si cambió (estirar, volver o cambiar de estado).
fn apply_height(session: &mut DockSession, surface: &mut Surface) {
    let height = window_height(session);
    if (height - session.update_height).abs() < 0.5 {
        return;
    }
    match surface.update_resize_height(height, dokka_theme::updates::SHADOW_MARGIN) {
        Ok(shift) => {
            session.update_height = height;
            // Si la ventana tuvo que subir, el dibujo se queda donde estaba.
            if let Some(window) = session.update_window.as_mut() {
                window.begin_shift(shift);
            }
        }
        Err(_) => eprintln!("Dokka no pudo cambiar el alto de la ventana de actualización"),
    }
}

/// Avanza la animación de estirar; el redibujo y el ajuste de la ventana
/// los hace `render_update`. `true` si aún se mueve.
pub(crate) fn advance_update(session: &mut DockSession, seconds: f32) -> bool {
    if !session.update_open {
        return false;
    }
    session
        .update_window
        .as_mut()
        .is_some_and(|window| window.advance(seconds))
}

/// Estira o devuelve la ventana: dice a la isla cuánto cabe en pantalla.
fn toggle_update_zoom(session: &mut DockSession, surface: &mut Surface) {
    let [_, work_height] = surface.work_area_logical(true);
    let room = work_height
        - dokka_theme::updates::SHADOW_MARGIN * 2.0
        - dokka_theme::updates::ZOOM_SCREEN_MARGIN * 2.0;
    if let Some(window) = session.update_window.as_mut() {
        window.set_max_height(room);
        window.toggle_zoom();
    }
    apply_height(session, surface);
}

/// Botón abajo: la isla lo recuerda; en la franja arrastra Windows.
pub(crate) fn press_over_update(session: &mut DockSession, surface: &Surface, x: f32, y: f32) {
    if !in_content(window_height(session), x, y) {
        session.update_pressed = false;
        return;
    }
    session.update_pressed = true;
    let is_drag = {
        let Some(window) = session.update_window.as_mut() else {
            return;
        };
        window.press(x, y);
        window.drag_zone(x, y)
    };
    if is_drag {
        surface.update_begin_drag();
        session.update_pressed = false;
    }
}

/// Movimiento: resalta lo que hay bajo el cursor.
pub(crate) fn move_over_update(session: &mut DockSession, x: f32, y: f32) {
    let height = window_height(session);
    let Some(window) = session.update_window.as_mut() else {
        return;
    };
    if !in_content(height, x, y) {
        window.pointer_left();
        return;
    }
    window.pointer_moved(x, y);
}

/// El cursor sale: se apaga el resaltado.
pub(crate) fn leave_update(session: &mut DockSession) {
    session.update_pressed = false;
    if let Some(window) = session.update_window.as_mut() {
        window.pointer_left();
    }
}

/// Suelta el botón: ejecuta la acción de la isla.
pub(crate) fn click_update(
    session: &mut DockSession,
    surface: &mut Surface,
    x: f32,
    y: f32,
) -> Result<(), Box<dyn Error>> {
    let action = session
        .update_window
        .as_mut()
        .and_then(|window| window.release(x, y));
    let Some(action) = action else {
        return Ok(());
    };
    match action {
        UpdateAction::Close => close_updates(session, surface),
        UpdateAction::Minimize => surface.update_minimize(),
        UpdateAction::Zoom => toggle_update_zoom(session, surface),
        UpdateAction::Install => {
            if let Some(updater) = session.updater.as_ref() {
                updater.install();
            }
        }
        UpdateAction::Cancel => {
            if let Some(updater) = session.updater.as_ref() {
                updater.cancel();
            }
        }
        UpdateAction::Retry => {
            if let Some(updater) = session.updater.as_ref() {
                let status = updater.status();
                match &status {
                    dokka_model::UpdateStatus::Failed {
                        release: Some(_), ..
                    } => updater.install(),
                    _ => updater.check(),
                }
            }
        }
    }
    Ok(())
}

/// Rueda sobre la ventana: baja las novedades.
pub(crate) fn scroll_update(session: &mut DockSession, delta: i16) {
    if !session.update_open {
        return;
    }
    let Some(window) = session.update_window.as_mut() else {
        return;
    };
    // Un paso de rueda son 120 unidades: baja un tramo de novedades.
    let step = f32::from(delta) / 120.0 * -dokka_theme::updates::SCROLL_STEP;
    window.scroll(step);
}

/// Atiende un evento de la ventana si es suyo. Devuelve si lo consumió.
pub(crate) fn handle_update_event(
    session: &mut DockSession,
    surface: &mut Surface,
    event: SurfaceEvent,
) -> Result<bool, Box<dyn Error>> {
    match event {
        SurfaceEvent::UpdateMoved { x, y } => move_over_update(session, x, y),
        SurfaceEvent::UpdateLeft => leave_update(session),
        SurfaceEvent::UpdatePressed { x, y } => press_over_update(session, surface, x, y),
        SurfaceEvent::UpdateClicked { x, y } => {
            if std::mem::take(&mut session.update_pressed) {
                click_update(session, surface, x, y)?;
            }
        }
        SurfaceEvent::UpdateDismissed | SurfaceEvent::UpdateEscape => {
            if session.update_open {
                close_updates(session, surface);
            }
        }
        SurfaceEvent::UpdateWheel { delta } => scroll_update(session, delta),
        _ => return Ok(false),
    }
    Ok(true)
}

/// Dibuja la ventana en su propio árbol visual si está abierta.
/// Solo repinta si cambió lo dibujado, como Preferencias.
pub(crate) fn render_update(
    session: &mut DockSession,
    surface: &mut Surface,
) -> Result<(), Box<dyn Error>> {
    if !session.update_open {
        return Ok(());
    }
    apply_height(session, surface);
    let Some(window) = session.update_window.as_mut() else {
        return Ok(());
    };
    let painted = window.painted();
    if session.update_painted.as_ref() == Some(&painted) {
        return Ok(());
    }
    surface.update_place(
        dokka_theme::updates::WIDTH,
        dokka_theme::updates::HEIGHT,
        dokka_theme::updates::SHADOW_MARGIN,
    )?;
    let scene = window.scene();
    session.renderer.draw_update(&scene)?;
    session.update_painted = Some(painted);
    Ok(())
}
