//! Tarjeta de música de dos por dos donde la ponga la rejilla, con carátula,
//! título, artista y controles grandes de anterior, pausa y siguiente.
//! La carátula es un icono con píxeles cuando hay foto; sin ella, un
//! marcador transparente sobre el plano de detrás. Siempre hay icono,
//! con o sin imagen: la cantidad de elementos no cambia. Oculta no se dibuja.

use std::sync::Arc;

use dokka_model::ControlItem;
use dokka_scene::{Bitmap, Icon, IconImage, Rect};
use dokka_theme::{Theme, control_center as measures, tray_glass as glass};

use super::ControlCenterProps;
use super::icons::ControlCenterIcons;
use super::layout::{ControlLayout, music_art, music_button};
use super::paint::{Pieces, flat, picture, shorten, subtitle, tile, title};

/// Suma la música si se ve: cristal, carátula, textos y los tres controles.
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
    pieces.push_tile(tile(theme, card, glass::TILE_RADIUS));
    pieces.push_flat(flat(art, measures::ART_RADIUS, theme.tray.circle));
    pieces.push_icon(artwork_icon(theme, art, props.artwork.as_ref()));
    pieces.push_text(title(
        theme,
        card.x + measures::PADDING,
        card.y + measures::MUSIC_TITLE_TOP,
        music_title(props),
    ));
    pieces.push_text(subtitle(
        theme,
        card.x + measures::PADDING,
        card.y + measures::MUSIC_SUBTITLE_TOP,
        music_artist(props),
    ));
    pieces.push_icon(picture(
        theme,
        &icons.previous,
        music_button(card, 0),
        measures::MUSIC_ICON_SIDE,
    ));
    pieces.push_icon(picture(
        theme,
        icons.toggle(props.now_playing.is_playing),
        music_button(card, 1),
        measures::MUSIC_ICON_SIDE,
    ));
    pieces.push_icon(picture(
        theme,
        &icons.next,
        music_button(card, 2),
        measures::MUSIC_ICON_SIDE,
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
