use std::sync::Arc;

use dokka_scene::{
    Color, Divider, Icon, IconImage, Overlay, Panel, PieceOwners, Rect, Text, TextAlign,
};
use dokka_theme::Theme;

use crate::dropdown_menu::layout::{PADDING, height, metrics};
use crate::dropdown_menu::{DropdownRow, DropdownStyle};

const ICON_GAP: f32 = 10.0;
/// Rojo de peligro sobre cristal claro y sobre cristal oscuro.
const RED: Color = Color::rgba(220, 38, 38, 255);
const RED_ON_DARK: Color = Color::rgba(248, 113, 113, 255);

fn faded(color: Color, alpha: u8) -> Color {
    Color { alpha, ..color }
}

fn panel(bounds: Rect, radius: f32, tint: Color, border: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: radius,
        border_width: if border.alpha == 0 { 0.0 } else { 1.0 },
        tint,
        border,
    }
}

/// El menú en `bounds`, con la acción `highlighted` resaltada.
pub fn dropdown_menu(
    theme: &Theme,
    style: DropdownStyle,
    bounds: Rect,
    rows: &[DropdownRow],
    highlighted: Option<usize>,
) -> Overlay {
    let clear = Color::rgba(0, 0, 0, 0);
    let sizes = metrics(style);
    let mut chosen = None;
    let mut icons = Vec::new();
    let mut texts = Vec::new();
    let mut dividers = Vec::new();
    let left = bounds.x + PADDING + sizes.inset;
    let has_icons = rows
        .iter()
        .any(|row| matches!(row, DropdownRow::Item(item) if item.icon.is_some()));
    let label = left
        + if has_icons {
            sizes.icon_column + ICON_GAP
        } else {
            0.0
        };
    let mut top = bounds.y + PADDING;
    for (index, row) in rows.iter().enumerate() {
        let middle = top + height(style, row) / 2.0;
        match row {
            DropdownRow::Item(item) => {
                // Con texto claro, el cristal es oscuro.
                let red = if theme.menu.text.red > 128 {
                    RED_ON_DARK
                } else {
                    RED
                };
                let color = if item.destructive {
                    red
                } else {
                    theme.menu.text
                };
                if highlighted == Some(index) {
                    let row = Rect {
                        x: bounds.x + PADDING,
                        y: top,
                        width: bounds.width - PADDING * 2.0,
                        height: sizes.row,
                    };
                    // Una píldora translúcida del color del texto.
                    let tint = faded(theme.menu.text, 26);
                    chosen = Some(panel(row, sizes.highlight_radius, tint, clear));
                }
                if let Some(build) = item.icon {
                    icons.push(Icon {
                        x: left + (sizes.icon_column - sizes.icon) / 2.0,
                        y: middle - sizes.icon / 2.0,
                        side: sizes.icon,
                        image: Some(IconImage::Drawing(Arc::new(build(color)))),
                        placeholder: clear,
                        placeholder_radius: 0.0,
                    });
                }
                texts.push(Text {
                    x: label,
                    center_y: middle,
                    content: item.label.clone(),
                    size: sizes.text,
                    is_bold: false,
                    color,
                    align: TextAlign::Left,
                });
            }
            DropdownRow::Separator => dividers.push(Divider {
                bounds: Rect {
                    x: left,
                    y: middle - 0.5,
                    width: bounds.width - (PADDING + sizes.inset) * 2.0,
                    height: 1.0,
                },
                color: faded(theme.menu.text, 38),
            }),
        }
        top += height(style, row);
    }
    Overlay {
        panel: panel(
            bounds,
            sizes.radius,
            theme.menu.background,
            theme.menu.border,
        ),
        highlight: chosen,
        tiles: Vec::new(),
        panel_shadow: None,
        tile_shadow: None,
        lift_shadow: None,
        pill: None,
        flat_panels: Vec::new(),
        dividers,
        cursors: Vec::new(),
        dots: Vec::new(),
        pointer: None,
        texts,
        icons,
        thumbnails: Vec::new(),
        controls: None,
        owners: PieceOwners::default(),
        opacity: 1.0,
        scale: 1.0,
        origin: (0.0, 0.0),
        liquid: Vec::new(),
        fused: Vec::new(),
    }
}
