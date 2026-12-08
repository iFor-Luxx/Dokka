//! Fusión de las gotas del Centro de control en un solo contorno.
//!
//! Tras montar las piezas, si no se edita y alguna gota se ha apartado,
//! agrupa los cristales de las 11 piezas (nunca deslizadores ni la burbuja)
//! que se tocan y describe su contorno mezclado. En reposo no hay fusión.

use dokka_liquid_glass::{LiquidMotion, fluid_blend, fuse};
use dokka_model::ControlItem;
use dokka_scene::{FusedGlass, GlassSource};
use dokka_theme::control_center as measures;

use super::paint::Pieces;

/// Contornos fundidos de las gotas visibles. Vacío en reposo o sin piezas.
pub(crate) fn liquid_fused(
    pieces: &Pieces,
    liquid: &[(ControlItem, LiquidMotion)],
) -> Vec<FusedGlass> {
    if pieces.liquid.is_empty() || liquid.is_empty() {
        return Vec::new();
    }
    let motions: Vec<LiquidMotion> = liquid.iter().map(|(_, motion)| *motion).collect();
    let blend = fluid_blend(&motions, measures::FUSE_BLEND);
    if blend < 1.0 {
        return Vec::new();
    }
    let shapes: Vec<dokka_scene::Panel> = pieces
        .liquid
        .iter()
        .filter_map(|drop| pieces.tiles.get(drop.tile).cloned())
        .collect();
    if shapes.len() < 2 {
        return Vec::new();
    }
    fuse(&shapes, measures::FUSE_REACH, blend)
        .into_iter()
        .filter_map(|group| {
            let members: Vec<usize> = group
                .members
                .iter()
                .filter_map(|slot| pieces.liquid.get(*slot).map(|drop| drop.tile))
                .collect();
            let look = group
                .members
                .iter()
                .filter_map(|slot| shapes.get(*slot))
                .max_by_key(|panel| panel.tint.alpha)
                .cloned()?;
            Some(FusedGlass {
                members,
                outlines: group.outlines,
                look,
                source: GlassSource::Desktop,
            })
        })
        .collect()
}
