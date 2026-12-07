//! Ayudas para pintar las piezas del Centro de control: cristal translúcido,
//! formas planas, iconos centrados y textos. Cada zona añade lo suyo a `Pieces`.

use std::sync::Arc;

use dokka_scene::{
    Color, Drawing, GlassSource, Icon, IconImage, LiquidPiece, Panel, PieceOwners, Rect, Text,
    TextAlign,
};
use dokka_theme::{Theme, control_center as measures, tray_glass as glass};

/// Lo que aporta una zona del panel: piezas, planos, textos e iconos.
#[derive(Debug, Clone, Default)]
pub(crate) struct Pieces {
    pub tiles: Vec<Panel>,
    pub flats: Vec<Panel>,
    pub texts: Vec<Text>,
    pub icons: Vec<Icon>,
    pub liquid: Vec<LiquidPiece>,
    /// Dueño explícito de cada plano, texto e icono, en su mismo orden.
    pub owners: PieceOwners,
    /// Índice en `tiles` del cristal principal en curso: lo que se empuje
    /// después queda anotado como suyo.
    current: Option<usize>,
}

impl Pieces {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// Guarda el cristal y lo marca como pieza en curso para lo que siga.
    pub(crate) fn push_tile(&mut self, tile: Panel) -> usize {
        let index = self.tiles.len();
        self.tiles.push(tile);
        self.current = Some(index);
        index
    }

    /// Guarda un plano anotado con la pieza en curso.
    pub(crate) fn push_flat(&mut self, flat: Panel) {
        self.flats.push(flat);
        self.owners.flats.push(self.current);
    }

    /// Guarda varios planos, cada uno con la pieza en curso.
    pub(crate) fn extend_flats(&mut self, flats: impl IntoIterator<Item = Panel>) {
        for flat in flats {
            self.push_flat(flat);
        }
    }

    /// Guarda un texto anotado con la pieza en curso.
    pub(crate) fn push_text(&mut self, text: Text) {
        self.texts.push(text);
        self.owners.texts.push(self.current);
    }

    /// Guarda un icono anotado con la pieza en curso.
    pub(crate) fn push_icon(&mut self, icon: Icon) {
        self.icons.push(icon);
        self.owners.icons.push(self.current);
    }

    /// Marca la pieza como gota sobre el escritorio.
    pub(crate) fn push_liquid(&mut self, tile: usize) {
        self.liquid.push(LiquidPiece {
            tile,
            source: GlassSource::Desktop,
        });
    }
}

/// Pieza de cristal casi sin tinte con su borde fino y brillante.
pub(crate) fn tile(theme: &Theme, bounds: Rect, radius: f32) -> Panel {
    tile_tinted(theme, bounds, radius, theme.tray.tile_translucent)
}

/// Pieza redonda blanca (círculo activo) con el mismo borde luminoso.
pub(crate) fn tile_tinted(theme: &Theme, bounds: Rect, radius: f32, tint: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: clip(radius, bounds),
        border_width: glass::TILE_BORDER_WIDTH,
        tint,
        border: theme.tray.tile_border,
    }
}

/// Pieza de gota con su borde luminoso propio.
pub(crate) fn tile_tinted_with_border(
    bounds: Rect,
    radius: f32,
    tint: Color,
    border: Color,
) -> Panel {
    Panel {
        bounds,
        corner_radius: clip(radius, bounds),
        border_width: glass::LIQUID_BORDER_WIDTH,
        tint,
        border,
    }
}

/// Aclara el tinte de reposo hacia el blanco con la luz (0 reposo, 1 pulsado):
/// alfa = base + (255 - base) * luz * `LIQUID_LIGHT`. Con luz cero no cambia.
pub(crate) fn lighten(base: Color, glow: f32) -> Color {
    let clamped = glow.clamp(0.0, 1.0);
    let base_alpha = base.alpha as f32;
    let alpha = (base_alpha + (255.0 - base_alpha) * clamped * measures::LIQUID_LIGHT)
        .round()
        .clamp(0.0, 255.0) as u8;
    Color { alpha, ..base }
}

/// Forma plana sin borde: círculo interior, carátula o barra.
pub(crate) fn flat(bounds: Rect, radius: f32, color: Color) -> Panel {
    Panel {
        bounds,
        corner_radius: clip(radius, bounds),
        border_width: 0.0,
        tint: color,
        border: color,
    }
}

/// Recorta el radio a la mitad del lado menor; nunca negativo.
pub(crate) fn clip(radius: f32, bounds: Rect) -> f32 {
    radius
        .min(bounds.width / 2.0)
        .min(bounds.height / 2.0)
        .max(0.0)
}

/// Icono centrado en su zona, con el dibujo ya construido.
pub(crate) fn picture(theme: &Theme, drawing: &Arc<Drawing>, area: Rect, side: f32) -> Icon {
    Icon {
        x: area.x + (area.width - side) / 2.0,
        y: area.y + (area.height - side) / 2.0,
        side,
        image: Some(IconImage::Drawing(Arc::clone(drawing))),
        placeholder: theme.tray.circle_icon,
        placeholder_radius: 0.0,
    }
}

pub(crate) fn title(theme: &Theme, x: f32, center_y: f32, content: String) -> Text {
    title_sized(theme, x, center_y, content, glass::TITLE_SIZE)
}

/// Título con tamaño dado: las cápsulas pasan el suyo, más pequeño.
pub(crate) fn title_sized(
    theme: &Theme,
    x: f32,
    center_y: f32,
    content: String,
    size: f32,
) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold: true,
        color: theme.tray.text,
        align: TextAlign::Left,
    }
}

pub(crate) fn subtitle(theme: &Theme, x: f32, center_y: f32, content: String) -> Text {
    subtitle_sized(theme, x, center_y, content, glass::SUBTITLE_SIZE)
}

/// Subtítulo con tamaño dado: las cápsulas pasan el suyo, más pequeño.
pub(crate) fn subtitle_sized(
    theme: &Theme,
    x: f32,
    center_y: f32,
    content: String,
    size: f32,
) -> Text {
    Text {
        x,
        center_y,
        content,
        size,
        is_bold: false,
        color: theme.tray.secondary,
        align: TextAlign::Left,
    }
}

pub(crate) fn shorten(content: &str) -> String {
    shorten_to(content, measures::TEXT_CHARACTERS)
}

/// Recorta al límite dado con "…": la música pasa 16, las cápsulas 12.
pub(crate) fn shorten_to(content: &str, limit: usize) -> String {
    if content.chars().count() <= limit {
        return content.to_owned();
    }
    let kept: String = content.chars().take(limit.saturating_sub(1)).collect();
    format!("{}…", kept.trim_end())
}
