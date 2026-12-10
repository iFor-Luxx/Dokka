use dokka_scene::Panel;
use windows::UI::Composition::{
    CompositionColorBrush, CompositionRoundedRectangleGeometry, CompositionSpriteShape, Compositor,
    ContainerVisual, RectangleClip, ShapeVisual, SpriteVisual,
};
use windows::core::{Interface, Result};
use windows_numerics::{Vector2, Vector3};

use std::cell::Cell;

use crate::windows_color::windows_color;

/// Cristal desenfocado con tinte y borde, que puede cambiar de tamaño.
/// El resaltado de un `Overlay` es plano (solo tinte, sin cristal):
/// se crea con `add_flat` para que el `HostBackdropBrush` no muestree
/// el fondo y tape el tinte.
pub(crate) struct PanelLayer {
    pub(crate) glass: Option<SpriteVisual>,
    pub(crate) glass_clip: Option<RectangleClip>,
    pub(crate) tint: ShapeVisual,
    pub(crate) tint_outline: CompositionRoundedRectangleGeometry,
    /// Último sitio y tamaño aplicados: quieto no toca nada, como la sombra.
    /// Empiezan en NaN (nunca iguales): la primera actualización siempre aplica,
    /// porque al crear la capa no se les da tamaño ni sitio.
    pub(crate) last_offset: Cell<(f32, f32)>,
    pub(crate) last_size: Cell<(f32, f32)>,
    pub(crate) last_outline: Cell<(f32, f32)>,
    /// Último tinte y radio de gota aplicados (solo gotas).
    pub(crate) last_liquid_tint: Cell<(u8, u8, u8, u8)>,
    pub(crate) last_liquid_radius: Cell<f32>,
    /// Último borde y grosor aplicados (planos animados por fotograma).
    pub(crate) last_border: Cell<(u8, u8, u8, u8)>,
    pub(crate) last_border_width: Cell<f32>,
}

impl PanelLayer {
    pub(crate) fn add(
        compositor: &Compositor,
        parent: &ContainerVisual,
        panel: &Panel,
    ) -> Result<Self> {
        let glass_clip = glass_clip(compositor, panel)?;
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        glass.SetClip(&glass_clip)?;

        let (tint, tint_outline) = tint_visual(compositor, panel)?;
        let children = parent.Children()?;
        children.InsertAtTop(&glass)?;
        children.InsertAtTop(&tint)?;
        Ok(Self {
            glass: Some(glass),
            glass_clip: Some(glass_clip),
            tint,
            tint_outline,
            last_offset: Cell::new((f32::NAN, f32::NAN)),
            last_size: Cell::new((f32::NAN, f32::NAN)),
            last_outline: Cell::new((f32::NAN, f32::NAN)),
            last_liquid_tint: Cell::new((0, 0, 0, 0)),
            last_liquid_radius: Cell::new(f32::NAN),
            last_border: Cell::new((0, 0, 0, 0)),
            last_border_width: Cell::new(f32::NAN),
        })
    }

    /// Pieza separada Liquid Glass (Centro de control y buscador): mismo
    /// cristal que `add`, pero el borde es un filo de luz en diagonal y
    /// lleva un brillo suave en la parte alta. Los degradados usan
    /// `MappingMode::Relative` y comparten la geometría del tinte, así que
    /// `update` solo redimensiona y no reconstruye nada.
    pub(crate) fn add_tile(
        compositor: &Compositor,
        parent: &ContainerVisual,
        panel: &Panel,
    ) -> Result<Self> {
        let glass_clip = glass_clip(compositor, panel)?;
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        glass.SetClip(&glass_clip)?;

        let (tint, tint_outline) = tile_visual(compositor, panel)?;
        let children = parent.Children()?;
        children.InsertAtTop(&glass)?;
        children.InsertAtTop(&tint)?;
        Ok(Self {
            glass: Some(glass),
            glass_clip: Some(glass_clip),
            tint,
            tint_outline,
            last_offset: Cell::new((f32::NAN, f32::NAN)),
            last_size: Cell::new((f32::NAN, f32::NAN)),
            last_outline: Cell::new((f32::NAN, f32::NAN)),
            last_liquid_tint: Cell::new((0, 0, 0, 0)),
            last_liquid_radius: Cell::new(f32::NAN),
            last_border: Cell::new((0, 0, 0, 0)),
            last_border_width: Cell::new(f32::NAN),
        })
    }

    /// Tinte plano con borde, sin cristal ni `HostBackdropBrush`.
    /// Para el resaltado del `Overlay` (píldora y menú) y los planos de la
    /// `Scene` sobre cristal de la misma ventana (Preferencias).
    pub(crate) fn add_flat(
        compositor: &Compositor,
        parent: &ContainerVisual,
        panel: &Panel,
    ) -> Result<Self> {
        let (tint, tint_outline) = tint_visual(compositor, panel)?;
        parent.Children()?.InsertAtTop(&tint)?;
        Ok(Self {
            glass: None,
            glass_clip: None,
            tint,
            tint_outline,
            last_offset: Cell::new((f32::NAN, f32::NAN)),
            last_size: Cell::new((f32::NAN, f32::NAN)),
            last_outline: Cell::new((f32::NAN, f32::NAN)),
            last_liquid_tint: Cell::new((0, 0, 0, 0)),
            last_liquid_radius: Cell::new(f32::NAN),
            last_border: Cell::new((0, 0, 0, 0)),
            last_border_width: Cell::new(f32::NAN),
        })
    }

    pub(crate) fn update(&self, panel: &Panel) -> Result<()> {
        let bounds = panel.bounds;
        let tint_key = (
            panel.tint.red,
            panel.tint.green,
            panel.tint.blue,
            panel.tint.alpha,
        );
        let border_key = (
            panel.border.red,
            panel.border.green,
            panel.border.blue,
            panel.border.alpha,
        );
        let outline = outline_size(panel);
        // Una pieza quieta no toca nada: cada ajuste obliga al compositor
        // a repintar, como ya hace la sombra. El interruptor cambia tinte,
        // borde y radio por fotograma sin reconstruir.
        if self.last_offset.get() == (bounds.x, bounds.y)
            && self.last_size.get() == (bounds.width, bounds.height)
            && self.last_outline.get() == outline
            && self.last_liquid_tint.get() == tint_key
            && self.last_border.get() == border_key
            && self.last_liquid_radius.get() == panel.corner_radius
            && self.last_border_width.get() == panel.border_width
        {
            return Ok(());
        }
        self.last_offset.set((bounds.x, bounds.y));
        self.last_size.set((bounds.width, bounds.height));
        self.last_outline.set(outline);
        self.last_liquid_tint.set(tint_key);
        self.last_border.set(border_key);
        self.last_liquid_radius.set(panel.corner_radius);
        self.last_border_width.set(panel.border_width);
        let offset = Vector3 {
            X: bounds.x,
            Y: bounds.y,
            Z: 0.0,
        };
        let size = Vector2 {
            X: bounds.width,
            Y: bounds.height,
        };
        if let (Some(glass), Some(clip)) = (&self.glass, &self.glass_clip) {
            glass.SetOffset(offset)?;
            glass.SetSize(size)?;
            clip.SetRight(size.X)?;
            clip.SetBottom(size.Y)?;
            let radius = Vector2 {
                X: panel.corner_radius,
                Y: panel.corner_radius,
            };
            clip.SetTopLeftRadius(radius)?;
            clip.SetTopRightRadius(radius)?;
            clip.SetBottomLeftRadius(radius)?;
            clip.SetBottomRightRadius(radius)?;
        }
        self.tint.SetOffset(offset)?;
        self.tint.SetSize(size)?;
        // Un panel escondido mide cero: restarle el borde daría un tamaño negativo,
        // que Windows rechaza y corta el resto del dibujo.
        let inset = panel.border_width / 2.0;
        self.tint_outline
            .SetOffset(Vector2 { X: inset, Y: inset })?;
        self.tint_outline.SetSize(Vector2 {
            X: outline.0,
            Y: outline.1,
        })?;
        self.tint_outline.SetCornerRadius(Vector2 {
            X: (panel.corner_radius - inset).max(0.0),
            Y: (panel.corner_radius - inset).max(0.0),
        })?;
        if let Ok(shapes) = self.tint.Shapes()
            && let Ok(shape) = shapes.GetAt(0)
            && let Ok(sprite) = shape.cast::<CompositionSpriteShape>()
        {
            if let Ok(fill) = sprite.FillBrush()
                && let Ok(color) = fill.cast::<CompositionColorBrush>()
            {
                let _ = color.SetColor(windows_color(panel.tint));
            }
            if let Ok(stroke) = sprite.StrokeBrush()
                && let Ok(color) = stroke.cast::<CompositionColorBrush>()
            {
                let _ = color.SetColor(windows_color(panel.border));
            }
            let _ = sprite.SetStrokeThickness(panel.border_width);
        }
        Ok(())
    }
}

/// Tamaño del trazo del tinte con su borde recortado, sin negativos.
pub(crate) fn outline_size(panel: &Panel) -> (f32, f32) {
    (
        (panel.bounds.width - panel.border_width).max(0.0),
        (panel.bounds.height - panel.border_width).max(0.0),
    )
}

/// Visual del tinte con su borde, compartido por el cristal y el plano.
pub(crate) fn tint_visual(
    compositor: &Compositor,
    panel: &Panel,
) -> Result<(ShapeVisual, CompositionRoundedRectangleGeometry)> {
    // El trazo se centra en el contorno: se mete medio grosor para que no se corte.
    let inset = panel.border_width / 2.0;
    // Sin esquinas redondas el radio saldría negativo y Windows lo rechaza.
    let tint_outline = rounded(compositor, (panel.corner_radius - inset).max(0.0))?;
    tint_outline.SetOffset(Vector2 { X: inset, Y: inset })?;
    let shape = compositor.CreateSpriteShapeWithGeometry(&tint_outline)?;
    shape.SetFillBrush(&compositor.CreateColorBrushWithColor(windows_color(panel.tint))?)?;
    shape.SetStrokeBrush(&compositor.CreateColorBrushWithColor(windows_color(panel.border))?)?;
    shape.SetStrokeThickness(panel.border_width)?;
    let tint = compositor.CreateShapeVisual()?;
    tint.Shapes()?.Append(&shape)?;
    Ok((tint, tint_outline))
}

/// Tinte de una pieza con filo de luz en el trazo y brillo alto encima.
/// Ambas formas comparten la misma geometría: un solo `update` las mueve.
pub(crate) fn tile_visual(
    compositor: &Compositor,
    panel: &Panel,
) -> Result<(ShapeVisual, CompositionRoundedRectangleGeometry)> {
    // El trazo se centra en el contorno: se mete medio grosor para que no se corte.
    let inset = panel.border_width / 2.0;
    // Sin esquinas redondas el radio saldría negativo y Windows lo rechaza.
    let tint_outline = rounded(compositor, (panel.corner_radius - inset).max(0.0))?;
    tint_outline.SetOffset(Vector2 { X: inset, Y: inset })?;
    let shape = compositor.CreateSpriteShapeWithGeometry(&tint_outline)?;
    shape.SetFillBrush(&compositor.CreateColorBrushWithColor(windows_color(panel.tint))?)?;
    shape.SetStrokeBrush(&crate::tile_brushes::edge_brush(compositor, panel.border)?)?;
    shape.SetStrokeThickness(panel.border_width)?;
    let sheen = compositor.CreateSpriteShapeWithGeometry(&tint_outline)?;
    sheen.SetFillBrush(&crate::tile_brushes::sheen_brush(compositor, panel.border)?)?;
    let tint = compositor.CreateShapeVisual()?;
    tint.Shapes()?.Append(&shape)?;
    tint.Shapes()?.Append(&sheen)?;
    Ok((tint, tint_outline))
}

pub(crate) fn rounded(
    compositor: &Compositor,
    radius: f32,
) -> Result<CompositionRoundedRectangleGeometry> {
    let outline = compositor.CreateRoundedRectangleGeometry()?;
    outline.SetCornerRadius(Vector2 {
        X: radius,
        Y: radius,
    })?;
    Ok(outline)
}

/// Recorte redondeado del cristal. Un recorte de rectángulo lo resuelve la
/// GPU sin máscara aparte, a diferencia del recorte geométrico, que obliga a
/// pintar cada pieza en una superficie intermedia en cada fotograma.
pub(crate) fn glass_clip(compositor: &Compositor, panel: &Panel) -> Result<RectangleClip> {
    let clip = compositor.CreateRectangleClip()?;
    let radius = Vector2 {
        X: panel.corner_radius,
        Y: panel.corner_radius,
    };
    clip.SetTopLeftRadius(radius)?;
    clip.SetTopRightRadius(radius)?;
    clip.SetBottomLeftRadius(radius)?;
    clip.SetBottomRightRadius(radius)?;
    clip.SetRight(panel.bounds.width)?;
    clip.SetBottom(panel.bounds.height)?;
    Ok(clip)
}
