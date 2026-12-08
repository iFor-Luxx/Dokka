use std::sync::Arc;

use dokka_scene::{Divider, Dot, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Size};
use dokka_theme::{Theme, network_language as measures, tray_glass as glass};

use super::layout::{circle_in, separator_rect, settings_row, status_row, title_row, vpn_row};
use super::texts::{PanelGeometry, panel_texts};
use super::{NetworkHit, NetworkIcons, NetworkPanelData, NetworkType};

/// Alto del panel de red: con VPN cabe una línea más.
pub fn network_size(has_vpn: bool) -> Size {
    Size {
        width: measures::PANEL_WIDTH,
        height: measures::network_height(has_vpn),
    }
}

/// Un solo cristal oscuro: título, estado con círculo e internet, línea
/// de VPN si la hay y ajustes. Sin VPN como antes: sin planos, una línea,
/// un punto, cuatro textos y dos iconos; con VPN un texto más.
pub fn network_panel(
    theme: &Theme,
    icons: &NetworkIcons,
    bounds: Rect,
    data: &NetworkPanelData,
) -> Overlay {
    let has_vpn = data.has_vpn();
    let geo = PanelGeometry {
        title: title_row(bounds),
        status: status_row(bounds),
        vpn: has_vpn.then(|| vpn_row(bounds)),
        settings: settings_row(bounds, has_vpn),
        circle: circle_in(status_row(bounds)),
    };
    let is_active = data.kind != NetworkType::Offline;
    Overlay {
        panel: glass(theme, bounds),
        tiles: Vec::new(),
        liquid: Vec::new(),
        fused: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        lift_shadow: None,
        pill: None,
        highlight: Some(settings_highlight(theme, geo.settings, data.highlighted)),
        flat_panels: Vec::new(),
        dividers: vec![separator(theme, bounds, has_vpn)],
        cursors: Vec::new(),
        dots: vec![Dot {
            x: geo.circle.x,
            y: geo.circle.y,
            diameter: geo.circle.width,
            color: if is_active {
                theme.tray.circle_active
            } else {
                theme.tray.circle
            },
        }],
        pointer: None,
        texts: panel_texts(theme, &geo, data),
        icons: vec![
            Icon {
                x: geo.circle.x + (geo.circle.width - measures::CIRCLE_ICON) / 2.0,
                y: geo.circle.y + (geo.circle.height - measures::CIRCLE_ICON) / 2.0,
                side: measures::CIRCLE_ICON,
                image: Some(IconImage::Drawing(icons.for_circle(data.kind, is_active))),
                placeholder: theme.tray.panel,
                placeholder_radius: 0.0,
            },
            Icon {
                x: geo.settings.x + geo.settings.width - glass::ROW_INSET - measures::CHEVRON_SIDE,
                y: geo.settings.y + (geo.settings.height - measures::CHEVRON_SIDE) / 2.0,
                side: measures::CHEVRON_SIDE,
                image: Some(IconImage::Drawing(Arc::clone(icons.chevron()))),
                placeholder: theme.tray.panel,
                placeholder_radius: 0.0,
            },
        ],
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
    }
}

/// Línea fina entre el estado y los ajustes, con el color del cristal.
fn separator(theme: &Theme, bounds: Rect, has_vpn: bool) -> Divider {
    Divider {
        bounds: separator_rect(bounds, has_vpn),
        color: theme.tray.separator,
    }
}

fn glass(theme: &Theme, bounds: Rect) -> Panel {
    Panel {
        bounds,
        corner_radius: capped(bounds, measures::PANEL_RADIUS),
        border_width: measures::PANEL_BORDER_WIDTH,
        tint: theme.tray.panel,
        border: theme.tray.panel_border,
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

fn settings_highlight(theme: &Theme, row: Rect, highlighted: Option<NetworkHit>) -> Panel {
    let hidden = Panel {
        bounds: Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        },
        corner_radius: 0.0,
        border_width: 0.0,
        tint: theme.tray.hover,
        border: theme.tray.hover,
    };
    if highlighted != Some(NetworkHit::Settings) {
        return hidden;
    }
    Panel {
        bounds: row,
        corner_radius: capped(row, measures::HIGHLIGHT_RADIUS),
        border_width: 0.0,
        tint: theme.tray.hover,
        border: theme.tray.hover,
    }
}
