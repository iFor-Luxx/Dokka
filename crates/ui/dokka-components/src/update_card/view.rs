use dokka_scene::{Icon, IconImage, Overlay, Panel, Rect, Size};
use dokka_theme::{Theme, update_card as measures};

use super::layout::{badge_rect, install_rect, later_rect};
use super::texts::panel_texts;
use super::{UpdateCardHit, UpdateCardIcons, UpdateCardProps};

/// Tamaño fijo de la tarjeta, como en la maqueta.
pub fn update_card_panel(
    theme: &Theme,
    icons: &UpdateCardIcons,
    bounds: Rect,
    props: &UpdateCardProps,
    hovered: Option<UpdateCardHit>,
) -> Overlay {
    let badge = badge_rect(bounds);
    let later = later_rect(bounds);
    let install = install_rect(bounds);
    Overlay {
        panel: glass(theme, bounds),
        tiles: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        pill: None,
        highlight: None,
        flat_panels: vec![
            badge_panel(theme, badge),
            button_panel(theme, later, hovered == Some(UpdateCardHit::Later)),
            primary_button_panel(theme, install, hovered == Some(UpdateCardHit::Install)),
        ],
        dividers: Vec::new(),
        cursors: Vec::new(),
        dots: Vec::new(),
        pointer: None,
        texts: panel_texts(theme, bounds, props),
        icons: vec![Icon {
            x: badge.x + (badge.width - measures::BADGE_ICON_SIDE) / 2.0,
            y: badge.y + (badge.height - measures::BADGE_ICON_SIDE) / 2.0,
            side: measures::BADGE_ICON_SIDE,
            image: Some(IconImage::Drawing(std::sync::Arc::clone(icons.badge()))),
            placeholder: theme.tray.circle_active,
            placeholder_radius: 0.0,
        }],
        thumbnails: Vec::new(),
        controls: None,
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
    }
}

/// Tamaño fijo de la tarjeta, como en la maqueta.
pub fn update_card_size() -> Size {
    Size {
        width: measures::PANEL_WIDTH,
        height: measures::PANEL_HEIGHT,
    }
}

/// Cristal único con borde fino y filo claro, como los demás paneles.
fn glass(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: capped(bounds, measures::PANEL_RADIUS),
        border_width: measures::PANEL_BORDER_WIDTH,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
    }
}

/// Fondo azul de la insignia con sus esquinas.
fn badge_panel(theme: &Theme, badge: Rect) -> Panel {
    Panel {
        bounds: badge,
        corner_radius: capped(badge, measures::BADGE_RADIUS),
        border_width: 0.0,
        tint: theme.tray.circle_active,
        border: theme.tray.circle_active,
    }
}

/// Fondo gris muy suave de cada botón, con resaltado al pasar el cursor.
fn button_panel(theme: &Theme, button: Rect, is_hovered: bool) -> Panel {
    let tint = if is_hovered {
        theme.updates.muted_hover
    } else {
        theme.updates.muted
    };
    Panel {
        bounds: button,
        corner_radius: capped(button, measures::BUTTON_RADIUS),
        border_width: 0.0,
        tint,
        border: tint,
    }
}

/// Botón principal en el color de acento, para distinguirlo de "Más tarde".
fn primary_button_panel(theme: &Theme, button: Rect, is_hovered: bool) -> Panel {
    let tint = if is_hovered {
        theme.updates.accent_hover
    } else {
        theme.updates.accent
    };
    Panel {
        bounds: button,
        corner_radius: capped(button, measures::BUTTON_RADIUS),
        border_width: 0.0,
        tint,
        border: tint,
    }
}

fn capped(tile: Rect, maximum: f32) -> f32 {
    if tile.width <= 0.0 || tile.height <= 0.0 {
        return 0.0;
    }
    maximum
        .min(tile.width / 2.0)
        .min(tile.height / 2.0)
        .max(0.0)
}
