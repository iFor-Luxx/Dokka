//! Contorno libre del cristal fundido como geometría D2D y camino de composición.
//!
//! Todas las líneas de `outlines` se vuelven figuras cerradas de una sola
//! `ID2D1PathGeometry`, en las mismas coordenadas que las piezas. El recorte
//! de la sombra es ese contorno restado de su rectángulo exterior.

use windows::Graphics::IGeometrySource2D;
use windows::UI::Composition::CompositionPath;
use windows::Win32::Graphics::Direct2D::Common::{
    D2D_RECT_F, D2D1_FIGURE_BEGIN_FILLED, D2D1_FIGURE_END_CLOSED, D2D1_FILL_MODE_ALTERNATE,
};
use windows::Win32::Graphics::Direct2D::{D2D1_COMBINE_MODE_EXCLUDE, ID2D1Factory, ID2D1Geometry};
use windows::core::{Interface, Result};
use windows_numerics::Vector2;

use crate::shadow_geometry::GeometrySource;

/// Todas las líneas como figuras cerradas en una sola geometría D2D.
/// Falla si no hay ninguna línea dibujable.
pub(crate) fn build_contour(
    factory: &ID2D1Factory,
    outlines: &[Vec<(f32, f32)>],
) -> Result<ID2D1Geometry> {
    // SAFETY: la factoría y las geometrías solo se usan en este hilo; el
    // `sink` se cierra siempre antes de envolver la geometría.
    let geometry = unsafe {
        let path = factory.CreatePathGeometry()?;
        let sink = path.Open()?;
        sink.SetFillMode(D2D1_FILL_MODE_ALTERNATE);
        let mut drawn = false;
        for outline in outlines {
            let Some(first) = outline.first() else {
                continue;
            };
            if outline.len() < 2 {
                continue;
            }
            sink.BeginFigure(
                Vector2 {
                    X: first.0,
                    Y: first.1,
                },
                D2D1_FIGURE_BEGIN_FILLED,
            );
            let rest: Vec<Vector2> = outline[1..]
                .iter()
                .map(|point| Vector2 {
                    X: point.0,
                    Y: point.1,
                })
                .collect();
            sink.AddLines(&rest);
            sink.EndFigure(D2D1_FIGURE_END_CLOSED);
            drawn = true;
        }
        sink.Close()?;
        if !drawn {
            return Err(windows::core::Error::from_thread());
        }
        let geometry: ID2D1Geometry = path.cast()?;
        geometry
    };
    Ok(geometry)
}

/// Esquinas del contorno (mínimo y máximo), si hay algún punto.
pub(crate) fn contour_bounds(outlines: &[Vec<(f32, f32)>]) -> Option<(f32, f32, f32, f32)> {
    let mut bounds: Option<(f32, f32, f32, f32)> = None;
    for outline in outlines {
        for point in outline {
            bounds = Some(match bounds {
                Some((min_x, min_y, max_x, max_y)) => (
                    min_x.min(point.0),
                    min_y.min(point.1),
                    max_x.max(point.0),
                    max_y.max(point.1),
                ),
                None => (point.0, point.1, point.0, point.1),
            });
        }
    }
    bounds
}

/// Envoltorio de composición para una geometría D2D ya creada.
pub(crate) fn composition_path(geometry: &ID2D1Geometry) -> Result<CompositionPath> {
    let source: IGeometrySource2D = GeometrySource {
        geometry: geometry.clone(),
    }
    .into();
    CompositionPath::Create(&source)
}

/// Rectángulo exterior menos el contorno, para el recorte de la sombra.
pub(crate) fn build_shadow_clip(
    factory: &ID2D1Factory,
    contour: &ID2D1Geometry,
    outlines: &[Vec<(f32, f32)>],
    margin: f32,
) -> Result<ID2D1Geometry> {
    let Some((min_x, min_y, max_x, max_y)) = contour_bounds(outlines) else {
        return Err(windows::core::Error::from_thread());
    };
    // SAFETY: como en `build_contour`.
    let geometry = unsafe {
        let outer = D2D_RECT_F {
            left: min_x - margin,
            top: min_y - margin,
            right: max_x + margin,
            bottom: max_y + margin,
        };
        let outer_geo = factory.CreateRectangleGeometry(&outer)?;
        let path = factory.CreatePathGeometry()?;
        let sink = path.Open()?;
        outer_geo.CombineWithGeometry(contour, D2D1_COMBINE_MODE_EXCLUDE, None, 0.25, &sink)?;
        sink.Close()?;
        let combined: ID2D1Geometry = path.cast()?;
        combined
    };
    Ok(geometry)
}

/// Tamaño que cubre el contorno más el margen de la sombra, desde (0, 0).
/// Los visuales viven en el origen con las coordenadas de las piezas.
pub(crate) fn fluid_extent(
    outlines: &[Vec<(f32, f32)>],
    border_width: f32,
    shadow: Option<dokka_scene::Shadow>,
) -> Option<(f32, f32)> {
    let (_, _, max_x, max_y) = contour_bounds(outlines)?;
    let margin = shadow
        .map(|spec| crate::shadow_layer::shadow_margin(&spec))
        .unwrap_or(0.0);
    let pad = (margin + border_width).max(0.0);
    Some(((max_x + pad).max(1.0), (max_y + pad).max(1.0)))
}
