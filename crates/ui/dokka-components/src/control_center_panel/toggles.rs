//! Interruptores del sistema (modo oscuro, Bluetooth, modo avión, ahorro
//! de energía, no molestar y mantener despierto) donde los ponga la rejilla.
//!
//! En 1x1 solo el círculo con su icono; en 2x1 cápsula con círculo, título y
//! subtítulo ("Activado" / "Desactivado" / "No disponible"). Encendido:
//! círculo azul con icono blanco; apagado: gris suave con icono oscuro;
//! no disponible: lo mismo atenuado. Lo oculto no se dibuja.

use dokka_model::{ControlItem, SystemToggle};
use dokka_scene::Rect;
use dokka_theme::{Theme, control_center as measures};

use super::ControlCenterProps;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, capsule_circle, capsule_text_x};
use super::paint::{Pieces, flat, picture, shorten_to, subtitle_sized, tile, title_sized};
use super::sizes::capsule_shows_text;

/// Suma los interruptores visibles, cada uno según su rectángulo real.
pub(crate) fn add_toggles(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
) {
    for item in ControlItem::EXTRAS {
        let Some(toggle) = item.toggle() else {
            continue;
        };
        let Some(slot) = layout.rect(item) else {
            continue;
        };
        add_toggle(
            pieces,
            theme,
            slot,
            toggle,
            props.toggles.get(toggle),
            icons,
        );
    }
}

/// Un interruptor: cristal, círculo interior con su icono y, si cabe,
/// título con subtítulo de estado.
fn add_toggle(
    pieces: &mut Pieces,
    theme: &Theme,
    slot: Rect,
    toggle: SystemToggle,
    state: Option<bool>,
    icons: &ControlCenterIcons,
) {
    pieces.tiles.push(tile(theme, slot, slot.height / 2.0));
    pieces.flats.push(flat(
        capsule_circle(slot),
        measures::CAPSULE_CIRCLE_SIDE / 2.0,
        toggle_tint(theme, state),
    ));
    pieces.icons.push(picture(
        theme,
        icons.toggle_glyph(toggle, state),
        capsule_circle(slot),
        measures::CIRCLE_ICON_SIDE,
    ));
    if !capsule_shows_text(slot) {
        return;
    }
    let middle = slot.y + slot.height / 2.0;
    pieces.texts.push(title_sized(
        theme,
        capsule_text_x(slot),
        middle - measures::CAPSULE_TEXT_HALF,
        shorten_to(&toggle_name(toggle), measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_TITLE_SIZE,
    ));
    pieces.texts.push(subtitle_sized(
        theme,
        capsule_text_x(slot),
        middle + measures::CAPSULE_TEXT_HALF,
        shorten_to(&toggle_state_text(state), measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_SUBTITLE_SIZE,
    ));
}

/// Tinte del círculo: azul de acento si está encendido, gris suave si no
/// (también si no disponible: el icono atenuado marca la diferencia).
fn toggle_tint(theme: &Theme, state: Option<bool>) -> dokka_scene::Color {
    if state == Some(true) {
        theme.tray.circle_active
    } else {
        theme.tray.circle
    }
}

/// Nombre visible del interruptor, como en la galería.
fn toggle_name(toggle: SystemToggle) -> String {
    match toggle {
        SystemToggle::DarkMode => String::from("Modo oscuro"),
        SystemToggle::Bluetooth => String::from("Bluetooth"),
        SystemToggle::AirplaneMode => String::from("Modo avión"),
        SystemToggle::BatterySaver => String::from("Ahorro de energía"),
        SystemToggle::DoNotDisturb => String::from("No molestar"),
        SystemToggle::KeepAwake => String::from("Mantener despierto"),
    }
}

/// Subtítulo según el estado conocido.
fn toggle_state_text(state: Option<bool>) -> String {
    match state {
        Some(true) => String::from("Activado"),
        Some(false) => String::from("Desactivado"),
        None => String::from("No disponible"),
    }
}
