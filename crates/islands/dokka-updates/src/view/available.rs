//! Estado disponible: cabecera con el icono, tarjeta de novedades y pie.

use dokka_scene::{Panel, Rect, Scene, Text, TextAlign};
use dokka_theme::{Theme, updates as measures};

use super::super::state::UpdateWindow;
use super::super::texts::{subtitle, title};
use super::chrome::{app_icon, base_scene, traffic};
use super::footer::footer;
use super::notes::note_texts;
use super::veil::notes_veil;

/// Cabecera, tarjeta y pie de la versión disponible.
pub(super) fn scene(theme: &Theme, window: &UpdateWindow) -> Scene {
    let mut scene = base_scene(theme, window.layout_height());
    scene.icons.extend(traffic(theme, window));
    if window.status().release().is_none() {
        return scene;
    }
    header(theme, window, &mut scene);
    card(theme, window, &mut scene);
    scene.header_veil = Some(notes_veil(theme, window));
    footer(theme, window, &mut scene);
    scene
}

/// Icono, título, subtítulo y etiqueta de prueba.
fn header(theme: &Theme, window: &UpdateWindow, scene: &mut Scene) {
    scene.icons.push(app_icon(
        theme,
        measures::HEADER_LEFT,
        measures::HEADER_TOP,
        measures::ICON_SIDE,
        measures::ICON_RADIUS,
    ));
    let text_x = measures::HEADER_LEFT + measures::ICON_SIDE + measures::HEADER_GAP;
    let title_center = measures::HEADER_TOP + measures::TITLE_CENTER_OFFSET;
    scene.texts.push(Text {
        x: text_x,
        center_y: title_center,
        content: title(window.status()),
        size: measures::TITLE_SIZE,
        is_bold: true,
        color: theme.updates.text,
        align: TextAlign::Left,
    });
    let subtitle_center = title_center
        + measures::TITLE_SIZE / 2.0
        + measures::TITLE_GAP
        + measures::SUBTITLE_SIZE / 2.0;
    scene.texts.push(Text {
        x: text_x,
        center_y: subtitle_center,
        content: subtitle(window.status(), window.current()),
        size: measures::SUBTITLE_SIZE,
        is_bold: false,
        color: theme.updates.secondary,
        align: TextAlign::Left,
    });
    let Some(release) = window.status().release() else {
        return;
    };
    if !release.is_test {
        return;
    }
    let badge_top = subtitle_center + measures::SUBTITLE_SIZE / 2.0 + measures::TEST_GAP;
    let badge_height = measures::TEST_PAD_Y * 2.0 + measures::TEST_TEXT_SIZE;
    scene.flat_panels.push(Panel {
        bounds: Rect {
            x: text_x,
            y: badge_top,
            width: measures::TEST_WIDTH,
            height: badge_height,
        },
        corner_radius: measures::TEST_RADIUS,
        border_width: 0.0,
        tint: theme.updates.test_bg,
        border: theme.updates.test_bg,
    });
    scene.texts.push(Text {
        x: text_x + measures::TEST_WIDTH / 2.0,
        center_y: badge_top + badge_height / 2.0,
        content: "Versión de prueba".to_owned(),
        size: measures::TEST_TEXT_SIZE,
        is_bold: true,
        color: theme.updates.test_fg,
        align: TextAlign::Center,
    });
}

/// Tarjeta blanca con las novedades recortadas.
fn card(theme: &Theme, window: &UpdateWindow, scene: &mut Scene) {
    scene.flat_panels.push(Panel {
        bounds: Rect {
            x: measures::CARD_LEFT,
            y: measures::CARD_TOP,
            width: measures::card_width(),
            height: measures::card_height(window.layout_height()),
        },
        corner_radius: measures::CARD_RADIUS,
        border_width: measures::CARD_BORDER_WIDTH,
        tint: theme.updates.card,
        border: theme.updates.card_border,
    });
    let Some(release) = window.status().release() else {
        return;
    };
    scene.texts.extend(note_texts(
        theme,
        &release.notes,
        release.is_test,
        window.scroll_offset(),
        window.layout_height(),
    ));
}
