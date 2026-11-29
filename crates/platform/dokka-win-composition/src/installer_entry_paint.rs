//! Visuales estáticos de la entrada: fondo, montañas y el marco que las
//! recorta. El marco queda quieto con el tamaño y las esquinas de la foto, y
//! las montañas viajan dentro: nunca se ven fuera de la ventana.
//!
//! El alfa de los PNG se respeta porque se decodifican a PBGRA como la foto.
//! Las animaciones (viaje, desenfoque, fundidos) viven en
//! `installer_entry_layers` y las hace el compositor.

use std::sync::Arc;

use dokka_scene::IconImage;
use windows::UI::Composition::{CompositionEffectBrush, Compositor, ContainerVisual, SpriteVisual};
use windows::core::{HSTRING, Result};
use windows_numerics::{Vector2, Vector3};

use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_blur_factory};
use crate::painter::Painter;

/// Rectángulo de una capa de la entrada, como datos internos.
pub(crate) struct EntryRect {
    pub width: f32,
    pub height: f32,
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}

/// Montaña con desenfoque animable desde `blur_max`, ya colocada al inicio.
pub(crate) fn blurred_visual(
    compositor: &Compositor,
    painter: &Painter,
    bitmap: dokka_scene::Bitmap,
    blur_max: f32,
    rect: &EntryRect,
) -> Result<(SpriteVisual, CompositionEffectBrush)> {
    let surface = painter.paint(&IconImage::Pixels(Arc::new(bitmap)), rect.width)?;
    let brush_source = compositor.CreateSurfaceBrushWithSurface(&surface)?;
    let factory = create_blur_factory(compositor)?;
    let brush = factory.CreateBrush()?;
    brush.SetSourceParameter(&HSTRING::from(SOURCE_NAME), &brush_source)?;
    brush
        .Properties()?
        .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), blur_max)?;
    let visual = compositor.CreateSpriteVisual()?;
    visual.SetBrush(&brush)?;
    visual.SetSize(Vector2 {
        X: rect.width,
        Y: rect.height,
    })?;
    visual.SetOffset(Vector3 {
        X: rect.x,
        Y: rect.y,
        Z: 0.0,
    })?;
    Ok((visual, brush))
}

/// Fondo estático con el mismo tamaño que `playa`, dentro del marco.
pub(crate) fn still_visual(
    visual: &SpriteVisual,
    brush: &windows::UI::Composition::CompositionSurfaceBrush,
    rect: &EntryRect,
) -> Result<()> {
    visual.SetBrush(brush)?;
    visual.SetSize(Vector2 {
        X: rect.width,
        Y: rect.height,
    })?;
    visual.SetOffset(Vector3 {
        X: rect.x,
        Y: rect.y,
        Z: 0.0,
    })
}

/// Marco quieto en el sitio de la foto, recortado a sus esquinas: todo lo que
/// cuelga de él se ve solo dentro de la ventana.
pub(crate) fn entry_frame(compositor: &Compositor, rect: &EntryRect) -> Result<ContainerVisual> {
    let frame = compositor.CreateContainerVisual()?;
    frame.SetSize(Vector2 {
        X: rect.width,
        Y: rect.height,
    })?;
    frame.SetOffset(Vector3 {
        X: rect.x,
        Y: rect.y,
        Z: 0.0,
    })?;
    clip_to_photo(compositor, &frame, rect.width, rect.height, rect.radius)?;
    Ok(frame)
}

/// Recorte a las esquinas, igual que la foto del instalador.
fn clip_to_photo(
    compositor: &Compositor,
    visual: &ContainerVisual,
    width: f32,
    height: f32,
    radius: f32,
) -> Result<()> {
    let outline = compositor.CreateRoundedRectangleGeometry()?;
    outline.SetSize(Vector2 {
        X: width,
        Y: height,
    })?;
    outline.SetCornerRadius(Vector2 {
        X: radius,
        Y: radius,
    })?;
    visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&outline)?)
}
