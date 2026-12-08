use dokka_model::ControlItem;
use dokka_scene::Rect;

use super::ControlCenterHit;
use super::edit::{bubble_hit, piece_at, remove_at};
use super::layout::{arrange, music_button, slider_area, sound_mute_box};
use super::props::ControlCenterProps;
use crate::slider::{slider_hit, slider_track_bounds, slider_value_at};

/// Zona pulsable bajo el punto, solo entre los controles visibles: primero
/// los círculos y los botones de música, luego la Pantalla si se ve, el
/// silencio y el deslizador de Sonido y al final las cápsulas. Dibujo,
/// golpe y arrastre usan la misma geometría del componente `slider`.
/// Al editar, solo responden los botones "−" (el resto no hace su acción);
/// sin editar, la burbuja bajo la rejilla entra en modo editar.
pub fn control_center_hit(
    bounds: Rect,
    x: f32,
    y: f32,
    props: &ControlCenterProps,
    editing: bool,
) -> Option<ControlCenterHit> {
    let layout = arrange(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        editing,
    );
    if editing {
        if let Some(item) = remove_at(&layout, x, y) {
            return Some(ControlCenterHit::Remove(item));
        }
        return piece_at(&layout, x, y).map(ControlCenterHit::Grab);
    }
    for (item, hit) in [
        (ControlItem::Desktop, ControlCenterHit::Desktop),
        (ControlItem::Lock, ControlCenterHit::Lock),
        (ControlItem::TaskView, ControlCenterHit::TaskView),
        (ControlItem::Project, ControlCenterHit::Project),
        (ControlItem::Calculator, ControlCenterHit::Calculator),
        (ControlItem::ScreenClip, ControlCenterHit::ScreenClip),
        (ControlItem::Clock, ControlCenterHit::Clock),
        (ControlItem::TaskManager, ControlCenterHit::TaskManager),
    ] {
        if let Some(slot) = layout.rect(item)
            && contains(slot, x, y)
        {
            return Some(hit);
        }
    }
    if let Some(music) = layout.rect(ControlItem::Music) {
        for (index, hit) in [
            ControlCenterHit::Previous,
            ControlCenterHit::Toggle,
            ControlCenterHit::Next,
        ]
        .iter()
        .enumerate()
        {
            if contains(music_button(music, index), x, y) {
                return Some(*hit);
            }
        }
    }
    if let Some(card) = layout.rect(ControlItem::Brightness) {
        let area = slider_area(card);
        if let Some(level) = slider_hit(area, x, y) {
            return Some(ControlCenterHit::Brightness(level));
        }
    }
    if let Some(sound) = layout.rect(ControlItem::Sound) {
        if contains(sound_mute_box(sound), x, y) {
            return Some(ControlCenterHit::Mute);
        }
        let area = slider_area(sound);
        if let Some(level) = slider_hit(area, x, y) {
            return Some(ControlCenterHit::Slider(level));
        }
    }
    if let Some(network) = layout.rect(ControlItem::Network)
        && contains(network, x, y)
    {
        return Some(ControlCenterHit::Network);
    }
    if let Some(prefs) = layout.rect(ControlItem::Settings)
        && contains(prefs, x, y)
    {
        return Some(ControlCenterHit::Preferences);
    }
    if bubble_hit(bounds, layout.height(), x, y) {
        return Some(ControlCenterHit::Edit);
    }
    None
}

fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x < area.x + area.width && y >= area.y && y < area.y + area.height
}

/// Nivel de Sonido que corresponde a `x` mientras se arrastra, aunque el
/// cursor se pase de la barra: se queda en 0 o en 1. Sin Sonido visible
/// devuelve el nivel que ya había.
pub fn control_center_slider_value(bounds: Rect, x: f32, props: &ControlCenterProps) -> f32 {
    let layout = arrange(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        false,
    );
    let Some(card) = layout.rect(ControlItem::Sound) else {
        return props.volume.level;
    };
    let area = slider_area(card);
    slider_value_at(slider_track_bounds(area), x)
}

/// Nivel de Pantalla que corresponde a `x` mientras se arrastra, aunque el
/// cursor se pase de la barra: se queda en 0 o en 1. Misma geometría que
/// Sonido, en su tarjeta de encima. Sin Pantalla visible no hay nivel.
pub fn control_center_brightness_value(bounds: Rect, x: f32, props: &ControlCenterProps) -> f32 {
    let layout = arrange(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        false,
    );
    let Some(card) = layout.rect(ControlItem::Brightness) else {
        return props.brightness.unwrap_or(0.0);
    };
    let area = slider_area(card);
    slider_value_at(slider_track_bounds(area), x)
}

/// Pieza visible bajo el cursor, si hay alguna: la isla la usa al arrastrar
/// en modo editar. Misma rejilla que el dibujo y el golpe.
pub fn control_center_piece_at(
    bounds: Rect,
    x: f32,
    y: f32,
    props: &ControlCenterProps,
) -> Option<ControlItem> {
    let layout = arrange(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        false,
    );
    piece_at(&layout, x, y)
}

/// Las 11 piezas con gota (todo menos deslizadores), en orden de fábrica.
const LIQUID_ITEMS: [ControlItem; 11] = [
    ControlItem::Network,
    ControlItem::Music,
    ControlItem::Desktop,
    ControlItem::Lock,
    ControlItem::Settings,
    ControlItem::TaskView,
    ControlItem::Project,
    ControlItem::Calculator,
    ControlItem::ScreenClip,
    ControlItem::Clock,
    ControlItem::TaskManager,
];

/// Pieza con gota bajo el punto, por su rectángulo de reposo (no por el
/// botón interior): la música reacciona también en su fondo. `None` sin
/// centro o sobre deslizadores, burbuja o vacío.
pub fn control_center_liquid_at(
    bounds: Rect,
    props: &ControlCenterProps,
    x: f32,
    y: f32,
) -> Option<ControlItem> {
    let layout = arrange(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        false,
    );
    for item in LIQUID_ITEMS {
        if let Some(slot) = layout.rect(item)
            && contains(slot, x, y)
        {
            return Some(item);
        }
    }
    None
}

/// Rectángulo en reposo de este círculo, si se ve. La isla lo usa para
/// decidir el clic de la gota sobre su forma dibujada.
pub fn control_center_circle_slot(
    bounds: Rect,
    props: &ControlCenterProps,
    item: ControlItem,
) -> Option<Rect> {
    let layout = arrange(
        bounds,
        props.cells,
        props.hidden,
        props.brightness.is_some(),
        false,
    );
    layout.rect(item)
}
