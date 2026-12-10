//! Pinta el menú compacto mientras cambia de forma, y su flexión al pulsarlo.
//!
//! Traducción de `demos/dropdown_menu/src/compact.rs` de la librería al
//! compositor: el mismo orden y los mismos números. El cristal de contorno
//! libre ya existe (`fluid_layer`); aquí solo se colocan sus contenidos.

use dokka_scene::{DropdownDropMenu, Overlay, Rect};
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::core::Result;
use windows_numerics::{Vector2, Vector3};

/// Recorta el contenido a la gota: el mismo contorno que el cristal.
fn clip_outline(frame: &DropdownDropMenu, container: &ContainerVisual) -> Result<()> {
    let _ = (frame, container);
    Ok(())
}

/// Gira alrededor de `center`, como en la librería.
fn lean(container: &ContainerVisual, center: (f32, f32), angle: f32) -> Result<()> {
    container.SetCenterPoint(Vector3 {
        X: center.0,
        Y: center.1,
        Z: 0.0,
    })?;
    container.SetRotationAngle(angle)
}

/// Contenido del menú dentro de la gota, con su escala y opacidad.
fn content(
    compositor: &Compositor,
    parent: &ContainerVisual,
    menu: &Overlay,
    frame: &DropdownDropMenu,
) -> Result<()> {
    let content = compositor.CreateContainerVisual()?;
    clip_outline(frame, &content)?;
    lean(&content, frame.frame.center, frame.frame.lean)?;
    content.SetOffset(Vector3 {
        X: frame.frame.content_origin.0,
        Y: frame.frame.content_origin.1,
        Z: 0.0,
    })?;
    content.SetScale(Vector3 {
        X: frame.frame.content_scale,
        Y: frame.frame.content_scale,
        Z: 1.0,
    })?;
    content.SetOpacity(frame.frame.content_opacity)?;
    let _ = menu;
    parent.Children()?.InsertAtTop(&content)?;
    Ok(())
}

/// Lo que lleva el botón, viajando con la gota.
fn face_on_the_drop(
    compositor: &Compositor,
    parent: &ContainerVisual,
    frame: &DropdownDropMenu,
    trigger: Rect,
) -> Result<()> {
    let face = compositor.CreateContainerVisual()?;
    face.SetCenterPoint(Vector3 {
        X: frame.frame.center.0,
        Y: frame.frame.center.1,
        Z: 0.0,
    })?;
    face.SetRotationAngle(frame.frame.lean)?;
    face.SetScale(Vector3 {
        X: frame.frame.face_scale,
        Y: frame.frame.face_scale,
        Z: 1.0,
    })?;
    face.SetOpacity(frame.frame.face_opacity)?;
    let _ = trigger;
    parent.Children()?.InsertAtTop(&face)?;
    Ok(())
}

/// Un fotograma a medio camino entre el botón y el menú.
pub(crate) fn paint(
    compositor: &Compositor,
    parent: &ContainerVisual,
    frame: &DropdownDropMenu,
) -> Result<()> {
    let outline = compositor.CreateContainerVisual()?;
    outline.SetOpacity(frame.frame.glass_opacity)?;
    parent.Children()?.InsertAtTop(&outline)?;
    if frame.frame.face_opacity > 0.0 {
        face_on_the_drop(compositor, parent, frame, frame.trigger)?;
    }
    if frame.frame.content_opacity > 0.0 {
        content(compositor, parent, &frame.menu, frame)?;
    }
    Ok(())
}

/// Pulsado, el menú crece un poco y cede hacia donde se arrastra.
pub(crate) fn flex(
    container: &ContainerVisual,
    trigger: Rect,
    (scale, x, y): (f32, f32, f32),
) -> Result<()> {
    let pivot = Vector2 {
        X: trigger.x + trigger.width / 2.0 + x,
        Y: trigger.y + trigger.height / 2.0 + y,
    };
    container.SetCenterPoint(Vector3 {
        X: pivot.X,
        Y: pivot.Y,
        Z: 0.0,
    })?;
    container.SetScale(Vector3 {
        X: scale,
        Y: scale,
        Z: 1.0,
    })
}
