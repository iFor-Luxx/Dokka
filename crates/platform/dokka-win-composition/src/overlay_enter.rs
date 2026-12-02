//! Entrada del centro en bloque desde su icono con animaciones de Composition.
//!
//! Es el reverso de la salida (`overlay_dismiss.rs`): cada grupo de pieza
//! nace cerca del botón de la barra, transparente, y crece hasta su sitio. Usa
//! una sola curva suave de frenada (sin tramos rectos), como las entradas de
//! macOS: arranca rápido y se asienta despacio. Todas las piezas a la vez,
//! como un solo bloque. Se lanza una sola vez al abrir; si algo falla, el
//! centro simplemente aparece de golpe.

use dokka_scene::{ControlDismiss, Panel};
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::core::{HSTRING, Result};
use windows_numerics::{Vector2, Vector3};

use crate::overlay_dismiss::span;
use crate::overlay_piece_groups::{PieceGroups, piece_center, piece_middle};

/// Puntos de control de la curva de Bézier de frenada ("ease-out" marcado).
const EASE_X1: f32 = 0.22;
const EASE_Y1: f32 = 1.0;
const EASE_X2: f32 = 0.36;
const EASE_Y2: f32 = 1.0;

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

/// Anima un grupo desde el icono hasta su sitio: aparece, se desplaza y crece
/// a la vez con la misma curva.
fn enter_piece(
    compositor: &Compositor,
    group: &ContainerVisual,
    dx: f32,
    dy: f32,
    order: &ControlDismiss,
) -> Result<()> {
    let ease = compositor.CreateCubicBezierEasingFunction(
        Vector2 {
            X: EASE_X1,
            Y: EASE_Y1,
        },
        Vector2 {
            X: EASE_X2,
            Y: EASE_Y2,
        },
    )?;
    let opacity = compositor.CreateScalarKeyFrameAnimation()?;
    opacity.InsertKeyFrame(0.0, 0.0)?;
    opacity.InsertKeyFrameWithEasingFunction(1.0, 1.0, &ease)?;
    opacity.SetDuration(span(order.duration))?;
    group.StartAnimation(&HSTRING::from("Opacity"), &opacity)?;

    let shift = compositor.CreateVector3KeyFrameAnimation()?;
    shift.InsertKeyFrame(0.0, vector(dx, dy))?;
    shift.InsertKeyFrameWithEasingFunction(1.0, vector(0.0, 0.0), &ease)?;
    shift.SetDuration(span(order.duration))?;
    group.StartAnimation(&HSTRING::from("Offset"), &shift)?;

    let scale = compositor.CreateVector3KeyFrameAnimation()?;
    scale.InsertKeyFrame(0.0, vector_scale(order.end_scale))?;
    scale.InsertKeyFrameWithEasingFunction(1.0, vector_scale(1.0), &ease)?;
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
