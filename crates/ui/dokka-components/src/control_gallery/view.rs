//! Galería dibujada: cristal claro con la columna, las secciones al mismo
//! tamaño que el centro, el pie fijo y la sombra bajo la ventana.
//!
//! Cada control lo dibuja la vista previa del centro (`preview_panels`), no
//! otro dibujo. Los que ya están en el centro llevan un velo claro y el
//! nombre en gris, sin responder (el golpe los devuelve igual y la isla los
//! deja sin acción). Las piezas fijas (casilla, líneas, pie) viven en
//! `chrome`.

use std::sync::Arc;

use dokka_scene::{Divider, Drawing, Icon, IconImage, Overlay, Panel, Rect, Text, TextAlign};
use dokka_theme::{Theme, control_gallery as measures};

use super::super::control_center_panel::{ControlCenterIcons, preview_panels};
use super::categories::{CATEGORY_COUNT, category_name, item_name};
use super::chrome::{
    accept_label, accept_tile, capped, column_divider, footer_divider, hint_text, search_cursor,
    search_icon, search_text, search_tile,
};
use super::layout::{category_row, grid_view, list_view, place_sections, search_box};
use super::props::ControlGalleryProps;

/// Ventana de la galería sobre el cristal claro del tema.
pub fn gallery_panel(
    theme: &Theme,
    icons: &ControlCenterIcons,
    magnifier: &Arc<Drawing>,
    badges: &[Arc<Drawing>],
    gallery: Rect,
    props: &ControlGalleryProps,
) -> Overlay {
    let search = search_box(gallery);
    let with_brightness = props.center.brightness.is_some();
    let placed = place_sections(
        gallery,
        props.selected,
        &props.query,
        &props.center.arrangement,
        with_brightness,
        props.grid_scroll,
    );
    // La casilla y la fila elegida van planas: sin cristal propio no
    // oscurecen el fondo (con cristal se veían marrones sobre fondos cálidos).
    let mut tiles = vec![accept_tile(theme, gallery)];
    let mut flats = vec![search_tile(theme, search)];
    let mut texts = vec![
        search_text(theme, search, &props.query),
        hint_text(theme, gallery),
    ];
    texts.push(accept_label(theme, gallery));
    let mut overlay_icons = vec![search_icon(theme, magnifier, search)];
    let mut dividers = vec![
        column_divider(theme, gallery),
        footer_divider(theme, gallery),
    ];
    let mut layers = Layers {
        tiles: &mut tiles,
        flats: &mut flats,
        texts: &mut texts,
        icons: &mut overlay_icons,
        dividers: &mut dividers,
    };
    add_categories(
        theme,
        gallery,
        badges,
        props.selected,
        props.list_scroll,
        &mut layers,
    );
    add_sections(theme, icons, gallery, props, &placed, &mut layers);
    Overlay {
        panel: Panel {
            bounds: gallery,
            corner_radius: capped(gallery, measures::CORNER_RADIUS),
            border_width: measures::BORDER_WIDTH,
            tint: theme.tray.panel,
            border: theme.tray.panel_border,
        },
        tiles,
        panel_shadow: Some(dokka_scene::Shadow {
            color: theme.tray.shadow,
            blur: measures::SHADOW_BLUR,
            offset: (0.0, measures::SHADOW_OFFSET_Y),
        }),
        tile_shadow: None,
        pill: None,
        highlight: None,
        flat_panels: flats,
        dividers,
        cursors: vec![search_cursor(
            theme,
            search,
            &props.query,
            props.cursor_visible,
        )],
        dots: Vec::new(),
        pointer: None,
        texts,
        icons: overlay_icons,
        thumbnails: Vec::new(),
        controls: None,
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
    }
}

/// Listas de la ventana donde cada zona añade lo suyo.
struct Layers<'a> {
    tiles: &'a mut Vec<Panel>,
    flats: &'a mut Vec<Panel>,
    texts: &'a mut Vec<Text>,
    icons: &'a mut Vec<Icon>,
    dividers: &'a mut Vec<Divider>,
}

/// Filas de la columna con su cuadrito de color y su nombre.
fn add_categories(
    theme: &Theme,
    gallery: Rect,
    badges: &[Arc<Drawing>],
    selected: usize,
    list_scroll: f32,
    layers: &mut Layers<'_>,
) {
    let view = list_view(gallery);
    for index in 0..CATEGORY_COUNT {
        let row = category_row(gallery, index, list_scroll);
        if row.y + row.height < view.y || row.y > view.y + view.height {
            continue;
        }
        if index == selected {
            layers.flats.push(Panel {
                bounds: row,
                corner_radius: measures::ROW_RADIUS,
                border_width: 0.0,
                tint: theme.settings.hover,
                border: theme.settings.hover,
            });
        }
        let badge = Rect {
            x: row.x + measures::PADDING,
            y: row.y + (row.height - measures::BADGE_SIDE) / 2.0,
            width: measures::BADGE_SIDE,
            height: measures::BADGE_SIDE,
        };
        // Elegida: cuadrito azul con símbolo blanco; las demás, gris suave.
        let tint = if index == selected {
            theme.settings.switch_on
        } else {
            theme.tray.circle
        };
        layers.flats.push(Panel {
            bounds: badge,
            corner_radius: measures::BADGE_RADIUS,
            border_width: 0.0,
            tint,
            border: tint,
        });
        let drawing_index = if index == selected {
            index
        } else {
            index + CATEGORY_COUNT
        };
        if let Some(drawing) = badges.get(drawing_index) {
            layers.icons.push(Icon {
                x: badge.x + (badge.width - measures::BADGE_ICON_SIDE) / 2.0,
                y: badge.y + (badge.height - measures::BADGE_ICON_SIDE) / 2.0,
                side: measures::BADGE_ICON_SIDE,
                image: Some(IconImage::Drawing(Arc::clone(drawing))),
                placeholder: theme.menu.highlighted_text,
                placeholder_radius: 0.0,
            });
        }
        layers.texts.push(Text {
            x: badge.x + badge.width + measures::BADGE_TEXT_GAP,
            center_y: row.y + row.height / 2.0,
            content: category_name(index).to_owned(),
            size: measures::ROW_TEXT_SIZE,
            is_bold: index == selected,
            color: theme.tray.text,
            align: TextAlign::Left,
        });
    }
}

/// Secciones con cada control igual que en el centro y su nombre debajo.
fn add_sections(
    theme: &Theme,
    icons: &ControlCenterIcons,
    gallery: Rect,
    props: &ControlGalleryProps,
    placed: &[super::layout::PlacedSection],
    layers: &mut Layers<'_>,
) {
    let view = grid_view(gallery);
    for section in placed {
        if section.title.y + section.title.height >= view.y
            && section.title.y <= view.y + view.height
        {
            layers.texts.push(Text {
                x: section.title.x,
                center_y: section.title.y + measures::SECTION_TITLE_HEIGHT / 2.0 - 2.0,
                content: category_name(section.category).to_owned(),
                size: measures::SECTION_TITLE_SIZE,
                is_bold: true,
                color: theme.tray.secondary,
                align: TextAlign::Left,
            });
            layers.dividers.push(Divider {
                bounds: Rect {
                    x: section.title.x,
                    y: section.title.y + measures::SECTION_TITLE_HEIGHT - measures::DIVIDER_HEIGHT,
                    width: section.title.width,
                    height: measures::DIVIDER_HEIGHT,
                },
                color: theme.tray.separator,
            });
        }
        for cell in &section.items {
            let (mut tile, mut flat, mut text, mut icon) = preview_panels(
                theme,
                icons,
                cell.item,
                &props.center,
                (cell.tile.x, cell.tile.y),
            );
            // Atenuado = ya está en el centro; lo quitado se puede añadir.
            for piece in &mut tile {
                piece.tint = theme.tray.gallery_tile;
            }
            let dimmed = !props.center.arrangement.is_hidden(cell.item);
            if dimmed && let Some(first) = tile.first() {
                flat.push(Panel {
                    bounds: first.bounds,
                    corner_radius: first.corner_radius,
                    border_width: 0.0,
                    tint: theme.menubar.hover,
                    border: theme.menubar.hover,
                });
            }
            layers.tiles.append(&mut tile);
            layers.flats.append(&mut flat);
            layers.texts.append(&mut text);
            layers.icons.append(&mut icon);
            layers.texts.push(Text {
                x: cell.tile.x + cell.tile.width / 2.0,
                center_y: cell.label_y,
                content: item_name(cell.item).to_owned(),
                size: measures::LABEL_TEXT_SIZE,
                is_bold: false,
                color: if dimmed {
                    theme.tray.secondary
                } else {
                    theme.tray.text
                },
                align: TextAlign::Center,
            });
        }
    }
}
