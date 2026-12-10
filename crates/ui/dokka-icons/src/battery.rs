//! Icono de batería estilo Tahoe: barra de la barra superior y anillo.
//!
//! La barra es contorno fino y continuo con relleno interior concéntrico
//! (radio = exterior − separación) y borne en cápsula; el rayo de carga
//! es sólido (triángulos nativos) para leerse a tamaño de barra. El anillo
//! es pista completa suave más arco proporcional con puntas redondas.
//! Los colores llegan del tema (el rojo bajo es el del instalador).

use dokka_scene::{Color, Drawing, Shape};

use super::battery_strokes::{arc_into, arc_smooth, dot, rounded_outline_smooth};

/// Colores del icono de la barra y de la fila de lista.
#[derive(Debug, Clone, Copy)]
pub struct BatteryBarColors {
    /// Contorno y borne, al 45-60% de opacidad.
    pub outline: Color,
    /// Relleno normal (color del texto).
    pub fill: Color,
    /// Relleno cargando o por encima del 20%.
    pub ok: Color,
    /// Relleno con 20% o menos sin cargar.
    pub low: Color,
    /// Rayo sobre el relleno verde.
    pub bolt: Color,
}

/// Colores del anillo de la rejilla.
#[derive(Debug, Clone, Copy)]
pub struct BatteryRingColors {
    /// Pista completa (negro al 10%).
    pub track: Color,
    /// Arco cargando o por encima del 20%.
    pub ok: Color,
    /// Arco con 20% o menos sin cargar.
    pub low: Color,
}

const CENTER: f32 = 50.0;
/// Tramos de la vuelta completa: el arco no muestra facetas ni manchas.
const TRACK_SEGMENTS: usize = 96;

/// Cuerpo 74x40 (misma proporción que 21.6x11.6) y contorno fino.
const BODY: (f32, f32, f32, f32) = (10.0, 30.0, 74.0, 40.0);
const BODY_RADIUS: f32 = 12.0;
const BODY_WIDTH: f32 = 4.0;
/// Separación entre contorno y relleno; el radio interior es concéntrico.
const FILL_INSET: f32 = 6.5;

fn level01(percent: u8) -> f32 {
    (percent.min(100) as f32) / 100.0
}

fn ring_fill(percent: u8, charging: bool, colors: &BatteryRingColors) -> Color {
    if charging || percent > 20 {
        colors.ok
    } else {
        colors.low
    }
}

/// Icono de la barra y de la lista, estilo Tahoe. Cargando, el relleno es
/// verde completo con el rayo sólido encima para que se lea en pequeño.
pub fn battery_bar_icon(percent: u8, charging: bool, colors: &BatteryBarColors) -> Drawing {
    let mut shapes = Vec::new();
    rounded_outline_smooth(&mut shapes, BODY, BODY_RADIUS, (BODY_WIDTH, colors.outline));
    // Borne en media luna: cápsula separada del cuerpo.
    shapes.push(Shape::RoundedRect {
        x: 88.0,
        y: 42.5,
        width: 4.5,
        height: 15.0,
        radius: 2.25,
        color: colors.outline,
    });
    let inner_w = BODY.2 - FILL_INSET * 2.0;
    let fill_w = if charging {
        inner_w
    } else {
        (inner_w * level01(percent)).max(8.0)
    };
    let fill = if charging {
        colors.ok
    } else if percent <= 20 {
        colors.low
    } else {
        colors.fill
    };
    shapes.push(Shape::RoundedRect {
        x: BODY.0 + FILL_INSET,
        y: BODY.1 + FILL_INSET,
        width: fill_w,
        height: BODY.3 - FILL_INSET * 2.0,
        radius: BODY_RADIUS - FILL_INSET,
        color: fill,
    });
    if charging {
        bolt_into(&mut shapes, colors.bolt);
    }
    Drawing { shapes }
}

/// Rayo sólido centrado en el relleno: cuatro triángulos del mismo color;
/// el solape entre ellos no se nota por ser opaco.
fn bolt_into(out: &mut Vec<Shape>, color: Color) {
    let top = (54.0, 39.0);
    let notch_left = (42.0, 52.0);
    let kink_up = (49.0, 52.0);
    let tip = (39.0, 61.0);
    let edge_right = (52.0, 49.0);
    let kink_down = (46.0, 49.0);
    for triangle in [
        [top, notch_left, kink_up],
        [notch_left, kink_up, edge_right],
        [notch_left, edge_right, kink_down],
        [kink_up, tip, edge_right],
    ] {
        out.push(Shape::Triangle {
            points: triangle,
            color,
        });
    }
}

/// Hueco a cada lado de arriba, en grados, donde va el rayo al cargar.
const BOLT_GAP: f32 = 24.0;

/// Anillo de la rejilla: pista completa suave y arco proporcional desde
/// arriba en sentido horario, con puntas redondas. Verde o rojo. Cargando,
/// se abre arriba y lleva ahí el rayo, como el widget de baterías de Apple.
pub fn battery_ring(percent: u8, charging: bool, colors: &BatteryRingColors) -> Drawing {
    let mut shapes = Vec::new();
    let gap = if charging { BOLT_GAP } else { 0.0 };
    let full = 360.0 - gap * 2.0;
    let start = -90.0 + gap;
    // Con hueco, la pista lleva puntas redondas; cerrada, no hacen falta.
    let track = if charging { arc_into } else { arc_smooth };
    track(
        &mut shapes,
        (CENTER, CENTER),
        38.0,
        (9.0, colors.track),
        (start, full),
        TRACK_SEGMENTS,
    );
    let fill = ring_fill(percent, charging, colors);
    let sweep = full * level01(percent);
    if sweep <= 0.5 {
        shapes.push(dot(CENTER, CENTER - 38.0, 9.0, fill));
    } else {
        let steps = (TRACK_SEGMENTS as f32 * level01(percent)).round().max(8.0) as usize;
        let arc = (CENTER, CENTER);
        arc_into(&mut shapes, arc, 38.0, (9.0, fill), (start, sweep), steps);
        // Un repaso corrido medio tramo tapa las juntas, que si no se ven
        // como rayas.
        let half = sweep / steps as f32 / 2.0;
        arc_smooth(
            &mut shapes,
            arc,
            38.0,
            (9.0, fill),
            (start + half, sweep - half * 2.0),
            steps.saturating_sub(1),
        );
    }
    if charging {
        for points in [
            [(54.0, 0.0), (41.0, 14.0), (51.0, 14.0)],
            [(49.0, 10.0), (59.0, 10.0), (46.0, 24.0)],
        ] {
            shapes.push(Shape::Triangle {
                points,
                color: fill,
            });
        }
    }
    Drawing { shapes }
}
