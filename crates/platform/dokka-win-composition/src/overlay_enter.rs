//! Entrada del centro en bloque desde su icono con animaciones de Composition.
//!
//! Es el reverso de la salida (`overlay_dismiss.rs`): cada grupo de pieza
//! nace pequeño y transparente junto al botón de la barra y crece hasta su
//! sitio mientras se hace visible, deteniéndose suave al llegar. Todas las
//! piezas a la vez, como un solo bloque. Se lanza una sola vez al abrir; si
//! algo falla, el centro simplemente aparece de golpe.

use dokka_scene::{ControlDismiss, Panel};
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::core::{HSTRING, Result};
use windows_numerics::Vector3;

use crate::overlay_dismiss::span;
use crate::overlay_piece_groups::{PieceGroups, piece_center, piece_middle};

/// A mitad del tiempo ya queda poco por recorrer: sale rápido y frena.
const EASE_MID_PROGRESS: f32 = 0.5;
const EASE_MID_REMAINING: f32 = 0.3;
/// El cristal termina de hacerse visible antes que el movimiento.
const OPACITY_FULL: f32 = 0.6;

impl PieceGroups {
    /// Lanza la entrada: todas las piezas desde el icono a la vez. La orden
    /// reutiliza `ControlDismiss`: `end_scale` es la escala de partida.
    pub(crate) fn start_enter(
        &self,
        compositor: &Compositor,
        tiles: &[Panel],
        order: &ControlDismiss,
    ) -> Result<()> {
        if self.len() != tiles.len() {
            return Err(windows::core::Error::from_thread());
        }
        for (group, tile) in self.groups().iter().zip(tiles) {
            let (middle_x, middle_y) = piece_middle(tile);
            group.SetCenterPoint(piece_center(tile))?;
            let travel = 1.0 - order.end_scale;
            enter_piece(
                compositor,
                group,
                (order.target.0 - middle_x) * travel,
                (order.target.1 - middle_y) * travel,
                order,
            )?;
        }
        Ok(())
    }
}

/// Anima un grupo desde el icono hasta su sitio: aparece, se desplaza y crece.
fn enter_piece(
    compositor: &Compositor,
    group: &ContainerVisual,
    dx: f32,
    dy: f32,
    order: &ControlDismiss,
) -> Result<()> {
    let opacity = compositor.CreateScalarKeyFrameAnimation()?;
    opacity.InsertKeyFrame(0.0, 0.0)?;
    opacity.InsertKeyFrame(OPACITY_FULL, 1.0)?;
    opacity.InsertKeyFrame(1.0, 1.0)?;
    opacity.SetDuration(span(order.duration))?;
    group.StartAnimation(&HSTRING::from("Opacity"), &opacity)?;

    let shift = compositor.CreateVector3KeyFrameAnimation()?;
    shift.InsertKeyFrame(0.0, vector(dx, dy))?;
    shift.InsertKeyFrame(
        EASE_MID_PROGRESS,
        vector(dx * EASE_MID_REMAINING, dy * EASE_MID_REMAINING),
    )?;
    shift.InsertKeyFrame(1.0, vector(0.0, 0.0))?;
    shift.SetDuration(span(order.duration))?;
    group.StartAnimation(&HSTRING::from("Offset"), &shift)?;

    let start = order.end_scale;
    let middle = 1.0 + (start - 1.0) * EASE_MID_REMAINING;
    let scale = compositor.CreateVector3KeyFrameAnimation()?;
    scale.InsertKeyFrame(0.0, vector_scale(start))?;
    scale.InsertKeyFrame(EASE_MID_PROGRESS, vector_scale(middle))?;
    scale.InsertKeyFrame(1.0, vector_scale(1.0))?;
    scale.SetDuration(span(order.duration))?;
    group.StartAnimation(&HSTRING::from("Scale"), &scale)
}

fn vector(x: f32, y: f32) -> Vector3 {
    Vector3 { X: x, Y: y, Z: 0.0 }
}

fn vector_scale(side: f32) -> Vector3 {
    Vector3 {
        X: side,
        Y: side,
        Z: 1.0,
    }
}
