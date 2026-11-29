//! Aparatos de batería estilo SF Symbols: trazo propio y uniforme.
//!
//! Los seis usan el mismo grosor, puntas y uniones redondas, van centrados
//! ópticamente y se reconocen a 18-24 px. Las coordenadas son el dibujo
//! mismo; el color llega del tema.

use dokka_scene::{Color, Drawing};

use super::battery_strokes::{DEVICE_STROKE, arc_into, dot, rounded_outline, seg};

const CENTER: f32 = 50.0;

/// Audífonos: diadema en arco y dos almohadillas que la tocan.
pub fn battery_headset_icon(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    let width = (DEVICE_STROKE, color);
    arc_into(&mut shapes, (50.0, 58.0), 30.0, width, (195.0, 150.0), 40);
    rounded_outline(&mut shapes, (14.0, 48.0, 16.0, 32.0), 7.0, width);
    rounded_outline(&mut shapes, (70.0, 48.0, 16.0, 32.0), 7.0, width);
    Drawing { shapes }
}

/// Mouse: píldora vertical con línea de desplazamiento hasta la mitad.
pub fn battery_mouse_icon(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    let width = (DEVICE_STROKE, color);
    rounded_outline(&mut shapes, (32.0, 12.0, 36.0, 76.0), 18.0, width);
    shapes.push(seg((50.0, 19.0), (50.0, 40.0), DEVICE_STROKE, color));
    shapes.push(dot(50.0, 40.0, DEVICE_STROKE, color));
    Drawing { shapes }
}

/// Teclado: rectángulo ancho con dos filas de teclas y espaciadora.
pub fn battery_keyboard_icon(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    let width = (DEVICE_STROKE, color);
    rounded_outline(&mut shapes, (6.0, 28.0, 88.0, 44.0), 10.0, width);
    shapes.push(seg((18.0, 43.0), (82.0, 43.0), DEVICE_STROKE, color));
    shapes.push(seg((18.0, 52.0), (82.0, 52.0), DEVICE_STROKE, color));
    shapes.push(seg((38.0, 61.0), (62.0, 61.0), DEVICE_STROKE, color));
    for end in [18.0, 82.0] {
        shapes.push(dot(end, 43.0, DEVICE_STROKE, color));
        shapes.push(dot(end, 52.0, DEVICE_STROKE, color));
    }
    for end in [38.0, 62.0] {
        shapes.push(dot(end, 61.0, DEVICE_STROKE, color));
    }
    Drawing { shapes }
}

/// Mando: cuerpo redondeado con cruceta y dos botones en círculo.
pub fn battery_gamepad_icon(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    let width = (DEVICE_STROKE, color);
    rounded_outline(&mut shapes, (10.0, 30.0, 80.0, 40.0), 20.0, width);
    shapes.push(seg((34.0, 41.0), (34.0, 59.0), DEVICE_STROKE, color));
    shapes.push(seg((25.0, 50.0), (43.0, 50.0), DEVICE_STROKE, color));
    shapes.push(dot(34.0, 50.0, DEVICE_STROKE, color));
    for end in [41.0, 59.0] {
        shapes.push(dot(34.0, end, DEVICE_STROKE, color));
    }
    for end in [25.0, 43.0] {
        shapes.push(dot(end, 50.0, DEVICE_STROKE, color));
    }
    arc_into(&mut shapes, (58.0, 54.0), 5.0, width, (0.0, 360.0), 20);
    arc_into(&mut shapes, (70.0, 46.0), 5.0, width, (0.0, 360.0), 20);
    Drawing { shapes }
}

/// Portátil: pantalla con tapa y base en una línea.
pub fn battery_laptop_icon(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    let width = (DEVICE_STROKE, color);
    rounded_outline(&mut shapes, (26.0, 28.0, 48.0, 32.0), 6.0, width);
    shapes.push(seg((16.0, 68.0), (84.0, 68.0), DEVICE_STROKE, color));
    shapes.push(dot(16.0, 68.0, DEVICE_STROKE, color));
    shapes.push(dot(84.0, 68.0, DEVICE_STROKE, color));
    Drawing { shapes }
}

/// Accesorio genérico: círculo con punto central.
pub fn battery_accessory_icon(color: Color) -> Drawing {
    let mut shapes = Vec::new();
    arc_into(
        &mut shapes,
        (CENTER, CENTER),
        24.0,
        (DEVICE_STROKE, color),
        (0.0, 360.0),
        40,
    );
    shapes.push(dot(CENTER, CENTER, 9.0, color));
    Drawing { shapes }
}
