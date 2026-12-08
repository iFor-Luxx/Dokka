//! Fusión de fluido: agrupa las piezas que se tocan y mezcla sus campos.
//!
//! Cada pieza es un campo de distancias y los campos se mezclan con un
//! mínimo suave, así las superficies se hinchan una hacia la otra, se unen
//! y se separan sin piezas añadidas.

use std::collections::BTreeMap;

use dokka_scene::{Panel, Rect};

use crate::LiquidMotion;
use crate::outline::outlines;

/// Desplazamiento con el que la mezcla alcanza todo su valor.
const FULL_BLEND_AT: f32 = 6.0;

/// Un grupo de piezas que ya se afectan entre sí.
#[derive(Debug, Clone, PartialEq)]
pub struct Fusion {
    /// Índices de las piezas del grupo.
    pub members: Vec<usize>,
    /// Contornos cerrados del conjunto: uno si están unidas, varios si solo
    /// se están atrayendo.
    pub outlines: Vec<Vec<(f32, f32)>>,
}

/// El `blend` de este momento para `fuse`: crece hasta `full` con lo que se
/// ha movido la pieza más apartada. Solo pulsadas, sin moverlas, nada se
/// deforma.
pub fn fluid_blend(pieces: &[LiquidMotion], full: f32) -> f32 {
    let moved = pieces.iter().map(LiquidMotion::pulled).fold(0.0, f32::max);
    full * (moved / FULL_BLEND_AT).min(1.0)
}

/// Agrupa las piezas separadas menos de `reach` y calcula su contorno
/// mezclado. `blend` es lo que alcanza la mezcla: se unen con un hueco menor
/// que la mitad.
pub fn fuse(shapes: &[Panel], reach: f32, blend: f32) -> Vec<Fusion> {
    let mut group: Vec<usize> = (0..shapes.len()).collect();
    for (i, a) in shapes.iter().enumerate() {
        for (j, b) in shapes.iter().enumerate().skip(i + 1) {
            if gap(a.bounds, b.bounds) < reach {
                let (from, to) = (group.get(j).copied(), group.get(i).copied());
                if let (Some(from), Some(to)) = (from, to) {
                    group
                        .iter_mut()
                        .filter(|g| **g == from)
                        .for_each(|g| *g = to);
                }
            }
        }
    }
    let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (index, owner) in group.into_iter().enumerate() {
        members.entry(owner).or_default().push(index);
    }
    members
        .into_values()
        .filter(|list| list.len() > 1)
        .map(|list| {
            let inside: Vec<&Panel> = list.iter().filter_map(|&i| shapes.get(i)).collect();
            Fusion {
                outlines: outlines(&inside, blend),
                members: list,
            }
        })
        .collect()
}

/// Hueco entre dos rectángulos; 0 si se tocan.
fn gap(a: Rect, b: Rect) -> f32 {
    let x = (b.x - a.x - a.width).max(a.x - b.x - b.width).max(0.0);
    let y = (b.y - a.y - a.height).max(a.y - b.y - b.height).max(0.0);
    x.hypot(y)
}
