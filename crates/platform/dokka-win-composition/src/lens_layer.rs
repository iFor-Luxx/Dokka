//! Gota levantada del interruptor: sombra con el cristal encima.
//!
//! Desenfoca lo que tiene debajo en la ventana, lleva su tinte, un brillo
//! alto y un filo de luz en el borde, como la gota de la librería. Pensada
//! para moverse cada fotograma sin reconstruir. Solo Preferencias.

use dokka_scene::{Color, LiftedPiece};
use windows::UI::Composition::{
    CompositionColorBrush, CompositionRoundedRectangleGeometry, CompositionSpriteShape, Compositor,
    ContainerVisual, RectangleClip, ShapeVisual, SpriteVisual,
};
use windows::core::{HSTRING, Result};
use windows_numerics::{Vector2, Vector3};

use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_blur_factory};
use crate::shadow_layer::ShadowLayer;
use crate::windows_color::windows_color;

/// Desenfoque del fondo visto a través de la gota, como en la librería.
const LENS_BLUR: f32 = 7.0;

/// Cristal levantado con su sombra debajo, en su propio contenedor.
pub(crate) struct LensLayer {
    pub(crate) container: ContainerVisual,
    shadow: Option<ShadowLayer>,
    glass: SpriteVisual,
    clip: RectangleClip,
    shape: ShapeVisual,
    outline: CompositionRoundedRectangleGeometry,
    fill: CompositionColorBrush,
    body: CompositionSpriteShape,
    sheen: CompositionSpriteShape,
    last_border: Color,
    last_border_width: f32,
}

impl LensLayer {
    pub(crate) fn add(
        compositor: &Compositor,
        parent: &ContainerVisual,
        piece: &LiftedPiece,
    ) -> Result<Self> {
        let panel = &piece.panel;
        let container = compositor.CreateContainerVisual()?;
        parent.Children()?.InsertAtTop(&container)?;
        let shadow = ShadowLayer::add(compositor, &container, panel, &piece.shadow, &[]).ok();
        let brush = create_blur_factory(compositor)?.CreateBrush()?;
        brush.SetSourceParameter(
            &HSTRING::from(SOURCE_NAME),
            &compositor.CreateBackdropBrush()?,
        )?;
        brush
            .Properties()?
            .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), LENS_BLUR)?;
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetBrush(&brush)?;
        let clip = compositor.CreateRectangleClip()?;
        glass.SetClip(&clip)?;

        let outline = compositor.CreateRoundedRectangleGeometry()?;
        let inset = panel.border_width / 2.0;
        outline.SetOffset(Vector2 { X: inset, Y: inset })?;
        let fill = compositor.CreateColorBrushWithColor(windows_color(panel.tint))?;
        let body = compositor.CreateSpriteShapeWithGeometry(&outline)?;
        body.SetFillBrush(&fill)?;
        body.SetStrokeBrush(&crate::tile_brushes::edge_brush(compositor, panel.border)?)?;
        body.SetStrokeThickness(panel.border_width)?;
        let sheen = compositor.CreateSpriteShapeWithGeometry(&outline)?;
        sheen.SetFillBrush(&crate::tile_brushes::sheen_brush(compositor, panel.border)?)?;
        let shape = compositor.CreateShapeVisual()?;
        shape.Shapes()?.Append(&body)?;
        shape.Shapes()?.Append(&sheen)?;

        let children = container.Children()?;
        children.InsertAtTop(&glass)?;
        children.InsertAtTop(&shape)?;
        let mut layer = Self {
            container,
            shadow,
            glass,
            clip,
            shape,
            outline,
            fill,
            body,
            sheen,
            last_border: panel.border,
            last_border_width: panel.border_width,
        };
        layer.update(compositor, piece)?;
        Ok(layer)
    }

    /// Mueve, redimensiona y retiñe la gota sin reconstruir: sombra, cristal,
    /// tinte, brillo y filo. Quieta no recrea los degradados.
    pub(crate) fn update(&mut self, compositor: &Compositor, piece: &LiftedPiece) -> Result<()> {
        let panel = &piece.panel;
        if let Some(shadow) = &mut self.shadow {
            let _ = shadow.update(compositor, panel, &piece.shadow, &[]);
        }
        let bounds = panel.bounds;
        let offset = Vector3 {
            X: bounds.x,
            Y: bounds.y,
            Z: 0.0,
        };
        let size = Vector2 {
            X: bounds.width,
            Y: bounds.height,
        };
        let radius = Vector2 {
            X: panel.corner_radius,
            Y: panel.corner_radius,
        };
        self.glass.SetOffset(offset)?;
        self.glass.SetSize(size)?;
        self.clip.SetRight(size.X)?;
        self.clip.SetBottom(size.Y)?;
        self.clip.SetTopLeftRadius(radius)?;
        self.clip.SetTopRightRadius(radius)?;
        self.clip.SetBottomLeftRadius(radius)?;
        self.clip.SetBottomRightRadius(radius)?;
        self.shape.SetOffset(offset)?;
        self.shape.SetSize(size)?;
        self.outline.SetSize(Vector2 {
            X: (size.X - panel.border_width).max(0.0),
            Y: (size.Y - panel.border_width).max(0.0),
        })?;
        self.outline.SetCornerRadius(Vector2 {
            X: (radius.X - panel.border_width / 2.0).max(0.0),
            Y: (radius.Y - panel.border_width / 2.0).max(0.0),
        })?;
        self.fill.SetColor(windows_color(panel.tint))?;
        if self.last_border != panel.border || self.last_border_width != panel.border_width {
            self.body
                .SetStrokeBrush(&crate::tile_brushes::edge_brush(compositor, panel.border)?)?;
            self.body.SetStrokeThickness(panel.border_width)?;
            self.sheen
                .SetFillBrush(&crate::tile_brushes::sheen_brush(compositor, panel.border)?)?;
            self.last_border = panel.border;
            self.last_border_width = panel.border_width;
        }
        Ok(())
    }
}
