use dokka_scene::{Color, DRAWING_SIDE, Drawing, Shape};
use dokka_win_text::{CenteredText, TextPainter};
use windows::UI::Composition::{CompositionDrawingSurface, CompositionGraphicsDevice};
use windows::Win32::Graphics::Direct2D::Common::{D2D_RECT_F, D2D1_COLOR_F};
use windows::Win32::Graphics::Direct2D::{
    D2D1_ELLIPSE, D2D1_ROUNDED_RECT, D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE, ID2D1DeviceContext,
    ID2D1SolidColorBrush,
};
use windows::core::Result;
use windows_numerics::{Matrix3x2, Vector2};

use crate::fill_triangle::fill_triangle;
use crate::paint_surface::paint_surface;

/// Píxeles mínimos del mapa de un dibujo: los iconos grandes del dock,
/// que la lupa escala por GPU sin repintar, nunca bajan de aquí.
/// También cubre la entrada (capas nacidas diminutas que crecen al
/// tamaño completo) y la lupa a 200 % de DPI sin perder nitidez.
pub(crate) const MIN_DRAWING_PIXELS: u32 = 256;

/// Sobremuestreo sobre el tamaño en pantalla, como los textos.
pub(crate) const DRAWING_OVERSAMPLE: f32 = 2.0;

/// Aire en unidades del lienzo a cada lado del dibujo: el trazo y el
/// antialias del borde ya no se cortan en la superficie. Reutiliza el
/// sobremuestreo como margen para no añadir números nuevos; el visual
/// (`icon_layer`) lo compensa y el tamaño visible no cambia.
pub(crate) const DRAWING_BLEED: f32 = DRAWING_OVERSAMPLE;

/// Lado del lienzo con aire, en las mismas unidades del dibujo.
pub(crate) fn drawing_span() -> f32 {
    DRAWING_SIDE + DRAWING_BLEED * 2.0
}

/// Lado en píxeles de la superficie con aire: cubre el lienzo con aire
/// con la misma densidad que `pixels`, redondeando hacia arriba para no
/// truncar el borde derecho ni el inferior.
fn surface_side(pixels: u32) -> u32 {
    (pixels as f32 * drawing_span() / DRAWING_SIDE).ceil() as u32
}

/// Píxeles del mapa para un icono de `side` unidades lógicas
/// visto a `scale` píxeles por unidad: el doble del lado en pantalla,
/// sin bajar del mínimo de los iconos grandes del dock.
pub(crate) fn drawing_pixels(side: f32, scale: f32) -> u32 {
    ((side * scale * DRAWING_OVERSAMPLE).ceil() as u32).max(MIN_DRAWING_PIXELS)
}

pub(crate) fn paint_drawing(
    device: &CompositionGraphicsDevice,
    text: &TextPainter,
    drawing: &Drawing,
    pixels: u32,
) -> Result<CompositionDrawingSurface> {
    paint_surface(
        device,
        surface_side(pixels),
        surface_side(pixels),
        |context, offset| {
            // Misma densidad que antes: el contenido se pinta igual de nítido;
            // solo se desplaza el aire de cada lado.
            let density = pixels as f32 / DRAWING_SIDE;
            let bleed = DRAWING_BLEED * density;
            let transform = Matrix3x2 {
                M11: density,
                M12: 0.0,
                M21: 0.0,
                M22: density,
                M31: offset.x as f32 + bleed,
                M32: offset.y as f32 + bleed,
            };
            // SAFETY: el contexto está en pleno dibujo.
            unsafe {
                context.SetTransform(&transform);
                context.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            }
            for shape in &drawing.shapes {
                paint_shape(context, text, shape)?;
            }
            Ok(())
        },
    )
}

fn paint_shape(context: &ID2D1DeviceContext, text: &TextPainter, shape: &Shape) -> Result<()> {
    // SAFETY: el contexto está en pleno dibujo y los argumentos viven durante cada llamada.
    unsafe {
        match *shape {
            Shape::RoundedRect {
                x,
                y,
                width,
                height,
                radius,
                color,
            } => {
                let area = D2D1_ROUNDED_RECT {
                    rect: D2D_RECT_F {
                        left: x,
                        top: y,
                        right: x + width,
                        bottom: y + height,
                    },
                    radiusX: radius,
                    radiusY: radius,
                };
                context.FillRoundedRectangle(&area, &brush(context, color)?);
            }
            Shape::Circle {
                x,
                y,
                radius,
                color,
            } => {
                let circle = D2D1_ELLIPSE {
                    point: Vector2 { X: x, Y: y },
                    radiusX: radius,
                    radiusY: radius,
                };
                context.FillEllipse(&circle, &brush(context, color)?);
            }
            Shape::Line {
                from,
                to,
                width,
                color,
            } => {
                let start = Vector2 {
                    X: from.0,
                    Y: from.1,
                };
                let end = Vector2 { X: to.0, Y: to.1 };
                context.DrawLine(start, end, &brush(context, color)?, width, None);
            }
            Shape::Triangle { points, color } => {
                fill_triangle(context, &points, &brush(context, color)?)?;
            }
            Shape::Text {
                text: ref content,
                x,
                y,
                size,
                is_bold,
                color,
            } => {
                let line = CenteredText::centered(content, x, y, size, is_bold);
                text.draw(context, &brush(context, color)?, line)?;
            }
            Shape::Glyph {
                glyph,
                x,
                y,
                size,
                color,
            } => {
                text.draw_glyph(context, &brush(context, color)?, glyph, x, y, size)?;
            }
        }
    }
    Ok(())
}

fn brush(context: &ID2D1DeviceContext, color: Color) -> Result<ID2D1SolidColorBrush> {
    let channel = |value: u8| f32::from(value) / 255.0;
    let color = D2D1_COLOR_F {
        r: channel(color.red),
        g: channel(color.green),
        b: channel(color.blue),
        a: channel(color.alpha),
    };
    // SAFETY: `color` vive durante la llamada.
    unsafe { context.CreateSolidColorBrush(&color, None) }
}
