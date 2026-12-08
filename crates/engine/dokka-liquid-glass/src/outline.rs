//! Contorno del campo mezclado con «marching squares» y alisado.

use std::collections::BTreeMap;

use dokka_scene::Panel;

use crate::field::field;

/// Lado de cada celda del muestreo: menor, contorno más fino y más cálculo.
const CELL: f32 = 1.5;
/// Pasadas de alisado: la tensión superficial, que no deja picos.
const SMOOTHING: usize = 40;

/// Un borde de la rejilla: columna, fila y si es vertical.
type Edge = (usize, usize, bool);

/// Las líneas donde el campo mezclado vale cero.
pub(crate) fn outlines(shapes: &[&Panel], blend: f32) -> Vec<Vec<(f32, f32)>> {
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
