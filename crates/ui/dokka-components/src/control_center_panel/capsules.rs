//! Cápsulas del Centro de control: Red y Preferencias donde las ponga la
//! rejilla. Estadio totalmente redondo con círculo interior, título y
//! subtítulo. Lo oculto no se dibuja.

use dokka_model::{ControlItem, NetworkKind};
use dokka_scene::{Panel, Rect};
use dokka_theme::{Theme, control_center as measures};

use super::ControlCenterProps;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, capsule_circle, capsule_text_x};
use super::paint::{Pieces, flat, lighten, picture, shorten_to, subtitle_sized, tile, title_sized};

/// Suma las cápsulas visibles: cristal, círculo interior, textos e iconos.
/// Sin editar y con gota se pintan en `flex(reposo)` con todo dentro,
/// con el tinte aclarado desde su cristal normal y marcadas en `liquid`.
/// El borde y el grosor son siempre los de `tile`: el borde nunca cambia.
pub(crate) fn add_capsules(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
    editing: bool,
) {
    if let Some(rest) = layout.rect(ControlItem::Network) {
        add_network(pieces, theme, rest, props, icons, editing);
    }
    if let Some(rest) = layout.rect(ControlItem::Settings) {
        add_prefs(pieces, theme, rest, props, icons, editing);
    }
}

/// Rectángulo a dibujar y luz: `flex(rest)` con gota y sin editar, si no `rest`.
fn drop_drawn(
    props: &ControlCenterProps,
    item: ControlItem,
    rest: Rect,
    editing: bool,
) -> (Rect, f32, bool) {
    if !editing
        && let Some(motion) = props
            .liquid
            .iter()
            .find(|(found, _)| *found == item)
            .map(|(_, motion)| motion)
    {
        return (motion.flex(rest), motion.glow(), true);
    }
    (rest, 0.0, false)
}

/// Cristal de hoy en este rectángulo, solo con el tinte aclarado.
fn drop_tile(theme: &Theme, drawn: Rect, radius: f32, glow: f32) -> Panel {
    let crystal = tile(theme, drawn, radius);
    Panel {
        tint: lighten(crystal.tint, glow),
        ..crystal
    }
}

fn add_network(
    pieces: &mut Pieces,
    theme: &Theme,
    rest: Rect,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
    editing: bool,
) {
    let connected = network_connected(props);
    let (drawn, glow, is_drop) = drop_drawn(props, ControlItem::Network, rest, editing);
    let index = pieces.push_tile(drop_tile(theme, drawn, rest.height / 2.0, glow));
    pieces.push_flat(flat(
        capsule_circle(drawn),
        measures::CAPSULE_CIRCLE_SIDE / 2.0,
        circle_tint(theme, connected),
    ));
    let middle = drawn.y + drawn.height / 2.0;
    pieces.push_text(title_sized(
        theme,
        capsule_text_x(drawn),
        middle - measures::CAPSULE_TEXT_HALF,
        shorten_to(&network_name(props), measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_TITLE_SIZE,
    ));
    pieces.push_text(subtitle_sized(
        theme,
        capsule_text_x(drawn),
        middle + measures::CAPSULE_TEXT_HALF,
        shorten_to(&network_status(props), measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_SUBTITLE_SIZE,
    ));
    pieces.push_icon(picture(
        theme,
        icons.network_glyph(&props.network, connected),
        capsule_circle(drawn),
        measures::CIRCLE_ICON_SIDE,
    ));
    if is_drop {
        pieces.push_liquid(index);
    }
}

fn add_prefs(
    pieces: &mut Pieces,
    theme: &Theme,
    rest: Rect,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
    editing: bool,
) {
    let (drawn, glow, is_drop) = drop_drawn(props, ControlItem::Settings, rest, editing);
    let index = pieces.push_tile(drop_tile(theme, drawn, rest.height / 2.0, glow));
    pieces.push_flat(flat(
        capsule_circle(drawn),
        measures::CAPSULE_CIRCLE_SIDE / 2.0,
        theme.tray.circle,
    ));
    let middle = drawn.y + drawn.height / 2.0;
    pieces.push_text(title_sized(
        theme,
        capsule_text_x(drawn),
        middle - measures::CAPSULE_TEXT_HALF,
        shorten_to("Preferencias", measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_TITLE_SIZE,
    ));
    pieces.push_text(subtitle_sized(
        theme,
        capsule_text_x(drawn),
        middle + measures::CAPSULE_TEXT_HALF,
        shorten_to("Dokka", measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_SUBTITLE_SIZE,
    ));
    pieces.push_icon(picture(
        theme,
        &icons.preferences,
        capsule_circle(drawn),
        measures::CIRCLE_ICON_SIDE,
    ));
    if is_drop {
        pieces.push_liquid(index);
    }
}

/// Tinte del círculo de la cápsula: blanco si hay red, cristal apagado si no.
fn circle_tint(theme: &Theme, connected: bool) -> dokka_scene::Color {
    if connected {
        theme.tray.fill
    } else {
        theme.tray.circle
    }
}

fn network_connected(props: &ControlCenterProps) -> bool {
    props.network.has_internet && !matches!(props.network.kind, NetworkKind::Offline)
}

fn network_name(props: &ControlCenterProps) -> String {
    if props.network.name.is_empty() {
        String::from("Sin conexión")
    } else {
        props.network.name.clone()
    }
}

fn network_status(props: &ControlCenterProps) -> String {
    match (props.network.kind, props.network.has_internet) {
        (NetworkKind::Offline, _) => String::from("Desconectada"),
        (_, false) => String::from("Sin internet"),
        (NetworkKind::Ethernet, true) => String::from("Ethernet"),
        (NetworkKind::Wifi, true) => String::from("Wi-Fi"),
        (NetworkKind::Other, true) => String::from("Conectada"),
    }
}
