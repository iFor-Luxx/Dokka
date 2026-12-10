//! Fusión de fluido: cada forma es un campo de distancias y los campos se
//! mezclan con un mínimo suave, así las superficies se hinchan una hacia la
//! otra, se unen y se separan sin piezas añadidas. El contorno sale del campo
//! con «marching squares».

use std::collections::BTreeMap;

use dokka_scene::{Panel, Rect};

use crate::Liquid;

/// Lado de cada celda del muestreo: menor, contorno más fino y más cálculo.
const CELL: f32 = 1.5;
/// Desplazamiento con el que la mezcla alcanza todo su valor.
const FULL_BLEND_AT: f32 = 6.0;
/// Pasadas de alisado: la tensión superficial, que no deja picos.
const SMOOTHING: usize = 40;

/// Un grupo de formas que ya se afectan entre sí.
#[derive(Debug, Clone, PartialEq)]
pub struct Fusion {
    /// Índices de las formas del grupo.
    pub members: Vec<usize>,
    /// Contornos cerrados del conjunto: uno si están unidas, varios si solo se
    /// están atrayendo.
    pub outlines: Vec<Vec<(f32, f32)>>,
}

/// El `blend` de este momento para `fuse`: crece hasta `full` con lo que se ha
/// movido la pieza más apartada. Solo pulsadas, sin moverlas, nada se deforma.
pub fn fluid_blend(pieces: &[Liquid], full: f32) -> f32 {
    let moved = pieces.iter().map(Liquid::pulled).fold(0.0, f32::max);
    full * (moved / FULL_BLEND_AT).min(1.0)
}

/// Agrupa las formas separadas menos de `reach` y calcula su contorno mezclado.
/// `blend` es lo que alcanza la mezcla: se unen con un hueco menor que la mitad.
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

/// Distancia al borde de un rectángulo redondeado: negativa dentro.
fn distance(shape: &Panel, x: f32, y: f32) -> f32 {
    let Rect {
        x: left,
        y: top,
        width,
        height,
    } = shape.bounds;
    let radius = shape.corner_radius.min(width / 2.0).min(height / 2.0);
    let qx = (x - left - width / 2.0).abs() - width / 2.0 + radius;
    let qy = (y - top - height / 2.0).abs() - height / 2.0 + radius;
    qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - radius
}

/// Mínimo que redondea la unión de dos campos.
fn smooth_min(a: f32, b: f32, blend: f32) -> f32 {
    if blend <= 0.0 {
        return a.min(b);
    }
    let near = (blend - (a - b).abs()).max(0.0) / blend;
    a.min(b) - near * near * blend / 4.0
}

fn field(shapes: &[&Panel], blend: f32, x: f32, y: f32) -> f32 {
    shapes.iter().fold(f32::MAX, |total, shape| {
        smooth_min(total, distance(shape, x, y), blend)
    })
}

/// Un borde de la rejilla: columna, fila y si es vertical.
type Edge = (usize, usize, bool);

/// Las líneas donde el campo mezclado vale cero.
fn outlines(shapes: &[&Panel], blend: f32) -> Vec<Vec<(f32, f32)>> {
    let margin = blend + CELL * 2.0;
    let left = shapes.iter().map(|s| s.bounds.x).fold(f32::MAX, f32::min) - margin;
    let top = shapes.iter().map(|s| s.bounds.y).fold(f32::MAX, f32::min) - margin;
    let right = shapes
        .iter()
        .map(|s| s.bounds.x + s.bounds.width)
        .fold(f32::MIN, f32::max)
        + margin;
    let bottom = shapes
        .iter()
        .map(|s| s.bounds.y + s.bounds.height)
        .fold(f32::MIN, f32::max)
        + margin;
    let columns = ((right - left) / CELL).ceil().max(1.0) as usize + 1;
    let rows = ((bottom - top) / CELL).ceil().max(1.0) as usize + 1;
    let place = |column: usize, row: usize| (left + column as f32 * CELL, top + row as f32 * CELL);
    let values: Vec<f32> = (0..rows)
        .flat_map(|row| (0..columns).map(move |column| (column, row)))
        .map(|(column, row)| {
            let (x, y) = place(column, row);
            field(shapes, blend, x, y)
        })
        .collect();
    let at = |column: usize, row: usize| {
        values
            .get(row * columns + column)
            .copied()
            .unwrap_or(f32::MAX)
    };

    // Cada celda une dos de sus bordes (o dos parejas) por donde pasa el cero.
    let mut links: BTreeMap<Edge, Vec<Edge>> = BTreeMap::new();
    for row in 0..rows - 1 {
        for column in 0..columns - 1 {
            let corners = [
                at(column, row) < 0.0,
                at(column + 1, row) < 0.0,
                at(column + 1, row + 1) < 0.0,
                at(column, row + 1) < 0.0,
            ];
            let [nw, ne, se, sw] = corners;
            let north = (column, row, false);
            let south = (column, row + 1, false);
            let west = (column, row, true);
            let east = (column + 1, row, true);
            let crossed: Vec<Edge> = [
                (nw != ne, north),
                (ne != se, east),
                (sw != se, south),
                (nw != sw, west),
            ]
            .into_iter()
            .filter_map(|(cuts, edge)| cuts.then_some(edge))
            .collect();
            let pairs = match crossed.as_slice() {
                [a, b] => vec![(*a, *b)],
                // Dos esquinas opuestas dentro: decide el centro de la celda.
                [n, e, s, w] => {
                    let (x, y) = place(column, row);
                    let joined = field(shapes, blend, x + CELL / 2.0, y + CELL / 2.0) < 0.0;
                    if joined == nw {
                        vec![(*n, *e), (*s, *w)]
                    } else {
                        vec![(*n, *w), (*s, *e)]
                    }
                }
                _ => Vec::new(),
            };
            for (a, b) in pairs {
                links.entry(a).or_default().push(b);
                links.entry(b).or_default().push(a);
            }
        }
    }

    let point = |(column, row, vertical): Edge| {
        let (next_column, next_row) = if vertical {
            (column, row + 1)
        } else {
            (column + 1, row)
        };
        let (from, to) = (at(column, row), at(next_column, next_row));
        let part = (from / (from - to)).clamp(0.0, 1.0);
        let (x1, y1) = place(column, row);
        let (x2, y2) = place(next_column, next_row);
        (x1 + (x2 - x1) * part, y1 + (y2 - y1) * part)
    };

    let mut loops = Vec::new();
    while let Some((&start, _)) = links.first_key_value() {
        let mut line = Vec::new();
        let (mut previous, mut current) = (start, start);
        while let Some(next) = links.remove(&current) {
            line.push(point(current));
            let onward = next
                .iter()
                .copied()
                .find(|edge| *edge != previous && links.contains_key(edge));
            let Some(onward) = onward else {
                break;
            };
            (previous, current) = (current, onward);
        }
        if line.len() > 2 {
            smooth(&mut line);
            loops.push(line);
        }
    }
    loops
}

/// Acerca cada punto de un contorno cerrado a sus dos vecinos.
fn smooth(line: &mut Vec<(f32, f32)>) {
    let count = line.len();
    let mut next = line.clone();
    for _ in 0..SMOOTHING {
        let around = line.iter().cycle().skip(count - 1);
        let after = line.iter().cycle().skip(1);
        for ((out, here), (before, after)) in
            next.iter_mut().zip(line.iter()).zip(around.zip(after))
        {
            *out = (
                (before.0 + here.0 * 2.0 + after.0) / 4.0,
                (before.1 + here.1 * 2.0 + after.1) / 4.0,
            );
        }
        std::mem::swap(line, &mut next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dokka_scene::Color;

    fn circle(x: f32) -> Panel {
        Panel {
            bounds: Rect {
                x,
                y: 0.0,
                width: 66.0,
                height: 66.0,
            },
            corner_radius: 33.0,
            border_width: 1.0,
            tint: Color::rgba(255, 255, 255, 100),
            border: Color::rgba(255, 255, 255, 255),
        }
    }

    #[test]
    fn they_join_when_close_and_only_pull_when_a_bit_apart() {
        let loops = |x: f32| {
            fuse(&[circle(0.0), circle(x)], 11.5, 16.0)
                .first()
                .map(|group| group.outlines.len())
        };
        assert_eq!(loops(70.0), Some(1));
        assert_eq!(loops(76.0), Some(2));
        assert_eq!(loops(78.0), None);
    }
}
