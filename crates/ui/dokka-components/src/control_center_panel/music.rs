//! Tarjeta de música donde la ponga la rejilla, según su tamaño real.
//!
//! Small 2x1: carátula con título y artista al lado, sin botones. Medium 2x2:
//! como hoy (carátula arriba, textos debajo y controles abajo). Large 4x2:
//! carátula mayor a la izquierda, textos en medio y controles a la derecha.
//! Siempre hay icono, con o sin foto. Oculta no se dibuja.

use std::sync::Arc;

use dokka_model::ControlItem;
use dokka_scene::{Bitmap, Icon, IconImage, Rect};
use dokka_theme::{Theme, control_center as measures, tray_glass as glass};

use super::ControlCenterProps;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, music_art, music_button};
use super::paint::{
    Pieces, flat, picture, shorten, shorten_to, subtitle, subtitle_sized, tile, title, title_sized,
};
use super::sizes::{
    music_has_buttons, music_is_large, music_is_small, music_subtitle_pos, music_title_pos,
};

/// Suma la música si se ve: cristal, carátula, textos y, salvo en Small,
/// los tres controles.
pub(crate) fn add_music(
    pieces: &mut Pieces,
    theme: &Theme,
    layout: &ControlLayout,
    props: &ControlCenterProps,
    icons: &ControlCenterIcons,
) {
    let Some(card) = layout.rect(ControlItem::Music) else {
        return;
    };
    let art = music_art(card);
    pieces.tiles.push(tile(theme, card, glass::TILE_RADIUS));
    pieces
        .flats
        .push(flat(art, measures::ART_RADIUS, theme.tray.circle));
    pieces
        .icons
        .push(artwork_icon(theme, art, props.artwork.as_ref()));
    if music_is_small(card) || music_is_large(card) {
        add_side_texts(pieces, theme, card, art, props);
    } else {
        pieces.texts.push(title(
            theme,
            card.x + measures::PADDING,
            card.y + measures::MUSIC_TITLE_TOP,
            music_title(props),
        ));
        pieces.texts.push(subtitle(
            theme,
            card.x + measures::PADDING,
            card.y + measures::MUSIC_SUBTITLE_TOP,
            music_artist(props),
        ));
    }
    if !music_has_buttons(card) {
        return;
    }
    pieces.icons.push(picture(
        theme,
        &icons.previous,
        music_button(card, 0),
        measures::MUSIC_ICON_SIDE,
    ));
    pieces.icons.push(picture(
        theme,
        icons.toggle(props.now_playing.is_playing),
        music_button(card, 1),
        measures::MUSIC_ICON_SIDE,
    ));
    pieces.icons.push(picture(
        theme,
        &icons.next,
        music_button(card, 2),
        measures::MUSIC_ICON_SIDE,
    ));
}

/// Título y artista a la derecha de la carátula, centrados vertical.
fn add_side_texts(
    pieces: &mut Pieces,
    theme: &Theme,
    card: Rect,
    art: Rect,
    props: &ControlCenterProps,
) {
    let (title_x, title_y) = music_title_pos(card, art);
    let (subtitle_x, subtitle_y) = music_subtitle_pos(card, art);
    pieces.texts.push(title_sized(
        theme,
        title_x,
        title_y,
        shorten_to(&music_title(props), measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_TITLE_SIZE,
    ));
    pieces.texts.push(subtitle_sized(
        theme,
        subtitle_x,
        subtitle_y,
        shorten_to(&music_artist(props), measures::CAPSULE_TEXT_CHARACTERS),
        measures::CAPSULE_SUBTITLE_SIZE,
    ));
}

fn music_title(props: &ControlCenterProps) -> String {
    if props.now_playing.title.is_empty() {
        String::from("Nada en reproducción")
    } else {
        shorten(&props.now_playing.title)
    }
}

fn music_artist(props: &ControlCenterProps) -> String {
    shorten(&props.now_playing.artist)
}

/// La foto en el sitio del cuadro; sin foto, un marcador transparente
/// sobre el plano redondeado de detrás. Siempre hay icono, con o sin
/// imagen: la plataforma solo reconstruye la capa al pasar de una a otra.
fn artwork_icon(theme: &Theme, art: Rect, artwork: Option<&Arc<Bitmap>>) -> Icon {
    Icon {
        x: art.x,
        y: art.y,
        side: art.width,
        image: artwork.map(|bitmap| IconImage::Pixels(Arc::clone(bitmap))),
        placeholder: theme.tray.clear,
        placeholder_radius: 0.0,
    }
}
