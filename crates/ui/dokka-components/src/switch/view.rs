use dokka_liquid::{Lens, lens_panel};
use dokka_scene::{Color, Panel, Rect};
use dokka_theme::{Theme, settings as measures};

use super::SwitchProps;

/// Zona de toque del interruptor, alineada a la derecha de su fila con el
/// mismo aire que el texto a la izquierda.
pub fn switch_touch(row: Rect) -> Rect {
    Rect {
        x: row.x + row.width - measures::CONTENT_PADDING - measures::SWITCH_WIDTH,
        y: row.y + (row.height - measures::SWITCH_HEIGHT) / 2.0,
        width: measures::SWITCH_WIDTH,
        height: measures::SWITCH_HEIGHT,
    }
}

/// Pista redondeada con el color de encendido o apagado del tema.
fn switch_track_panel(theme: &Theme, touch: Rect, props: &SwitchProps) -> Panel {
    let tint = if props.on {
        theme.settings.switch_on
    } else {
        theme.settings.switch_off
    };
    Panel {
        bounds: touch,
        corner_radius: touch.height / 2.0,
        border_width: 0.0,
        tint,
        border: tint,
    }
}

/// Tirador alargado en cápsula blanca, con 2 de aire al borde.
pub fn switch_knob_bounds(touch: Rect, on: bool) -> Rect {
    let x = if on {
        touch.x + touch.width - measures::SWITCH_INSET - measures::SWITCH_KNOB_WIDTH
    } else {
        touch.x + measures::SWITCH_INSET
    };
    Rect {
        x,
        y: touch.y + (touch.height - measures::SWITCH_KNOB_HEIGHT) / 2.0,
        width: measures::SWITCH_KNOB_WIDTH,
        height: measures::SWITCH_KNOB_HEIGHT,
    }
}

/// Tirador como plano: los puntos son círculos y aquí hace falta una cápsula.
fn switch_knob_panel(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: bounds.height / 2.0,
        border_width: 0.0,
        tint: theme.settings.switch_knob,
        border: theme.settings.switch_knob,
    }
}

/// Pista y tirador, en ese orden. El estilo no cambia al moverse el tirador:
/// solo su posición, así `SceneLayers` lo mueve sin reconstruir.
pub fn switch_panels(theme: &Theme, touch: Rect, props: &SwitchProps) -> [Panel; 2] {
    [
        switch_track_panel(theme, touch, props),
        switch_knob_panel(theme, switch_knob_bounds(touch, props.on)),
    ]
}

fn mix(from: Color, to: Color, amount: f32) -> Color {
    let amount = amount.clamp(0.0, 1.0);
    let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount) as u8;
    Color {
        red: channel(from.red, to.red),
        green: channel(from.green, to.green),
        blue: channel(from.blue, to.blue),
        alpha: channel(from.alpha, to.alpha),
    }
}

/// Pista y tirador en movimiento. Con `lens.lift()` mayor que cero el tirador
/// es de cristal: píntalo como gota (desenfoque, tinte y filo) y con sombra.
pub fn switch_liquid(theme: &Theme, touch: Rect, lens: &Lens) -> [Panel; 2] {
    let (position, lift) = (lens.position(), lens.lift());
    let track = mix(
        theme.settings.switch_off,
        theme.settings.switch_on,
        position,
    );
    let rest = switch_knob_bounds(touch, false);
    let travel = switch_knob_bounds(touch, true).x - rest.x;
    let knob = theme.settings.switch_knob;
    let place = Rect {
        x: rest.x + travel * position,
        ..rest
    };
    let grown = (measures::SWITCH_LENS_WIDTH, measures::SWITCH_LENS_HEIGHT);
    [
        Panel {
            bounds: touch,
            corner_radius: touch.height / 2.0,
            border_width: 0.0,
            tint: track,
            border: track,
        },
        lens_panel(place, grown, lift, knob, knob),
    ]
}

/// Anima un interruptor que otra pieza ya dibujó en `touch`: cambia en
/// `panels` su pista y su tirador por los de `switch_liquid`. Devuelve el
/// tirador mientras es lente, para pintarlo encima como cristal.
pub fn switch_animate(
    theme: &Theme,
    panels: &mut [Panel],
    touch: Rect,
    lens: &Lens,
) -> Option<Panel> {
    let same = |a: f32, b: f32| (a - b).abs() < 0.5;
    let at = panels.iter().position(|panel| {
        let found = panel.bounds;
        same(found.x, touch.x) && same(found.y, touch.y) && same(found.width, touch.width)
    })?;
    let [track, knob] = switch_liquid(theme, touch, lens);
    match panels.get_mut(at..at + 2) {
        Some([under, over]) => (*under, *over) = (track, knob),
        _ => return None,
    }
    (lens.lift() > 0.0).then_some(knob)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn at_rest_it_matches_the_still_switch() {
        let theme = dokka_theme::light();
        let touch = Rect {
            x: 0.0,
            y: 0.0,
            width: measures::SWITCH_WIDTH,
            height: measures::SWITCH_HEIGHT,
        };
        for on in [false, true] {
            let still = switch_panels(&theme, touch, &SwitchProps { on });
            let liquid = switch_liquid(&theme, touch, &Lens::at(on));
            assert_eq!(liquid[0], still[0]);
            assert_eq!(liquid[1].bounds, still[1].bounds);
            assert_eq!(liquid[1].tint, still[1].tint);
        }
    }
}
