//! Gota "Liquid Glass": cristal redimensionable sin reconstruir.
//!
//! Reutiliza `PanelLayer` (cristal, tinte con filo y brillo de
//! `tile_brushes`) y solo añade lo que la gota mueve por fotograma: color
//! del tinte, radios (geometría del tinte y `RectangleClip`), tamaño y
//! posición. Nada se recrea por fotograma. Las piezas no marcadas se
//! comportan exactamente como hoy.

use dokka_scene::{GlassSource, Panel};
use windows::UI::Composition::{
    CompositionBrush, CompositionColorBrush, CompositionSpriteShape, Compositor, ContainerVisual,
};
use windows::core::{HSTRING, Interface, Result};
use windows_numerics::{Vector2, Vector3};

use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_blur_factory};
use crate::panel_layer::PanelLayer;
use crate::panel_layer::{glass_clip, outline_size, tile_visual};
use crate::windows_color::windows_color;

/// Radio del desenfoque propio dentro de la misma ventana.
const LIQUID_BLUR_RADIUS: f32 = 7.0;

/// Pincel del cristal según su fondo: escritorio o dentro de la ventana.
pub(crate) fn liquid_glass_brush(
    compositor: &Compositor,
    source: GlassSource,
) -> Result<CompositionBrush> {
    match source {
        GlassSource::Desktop => Ok(compositor.CreateHostBackdropBrush()?.cast()?),
        GlassSource::Window => {
            let factory = create_blur_factory(compositor)?;
            let brush = factory.CreateBrush()?;
            brush.SetSourceParameter(
                &HSTRING::from(SOURCE_NAME),
                &compositor.CreateBackdropBrush()?,
            )?;
            brush
                .Properties()?
                .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), LIQUID_BLUR_RADIUS)?;
            Ok(brush.cast()?)
        }
    }
}

impl PanelLayer {
    /// Gota con filo y brillo como `add_tile`, pero con su fondo propio.
    pub(crate) fn add_liquid(
        compositor: &Compositor,
        parent: &ContainerVisual,
        panel: &Panel,
        source: GlassSource,
    ) -> Result<Self> {
        let clip = glass_clip(compositor, panel)?;
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetBrush(&liquid_glass_brush(compositor, source)?)?;
        glass.SetClip(&clip)?;
        let (tint, outline) = tile_visual(compositor, panel)?;
        let children = parent.Children()?;
        children.InsertAtTop(&glass)?;
        children.InsertAtTop(&tint)?;
        Ok(Self {
            glass: Some(glass),
            glass_clip: Some(clip),
            tint,
            tint_outline: outline,
            last_offset: std::cell::Cell::new((f32::NAN, f32::NAN)),
            last_size: std::cell::Cell::new((f32::NAN, f32::NAN)),
            last_outline: std::cell::Cell::new((f32::NAN, f32::NAN)),
            last_liquid_tint: std::cell::Cell::new((0, 0, 0, 0)),
            last_liquid_radius: std::cell::Cell::new(f32::NAN),
            last_border: std::cell::Cell::new((0, 0, 0, 0)),
            last_border_width: std::cell::Cell::new(f32::NAN),
        })
    }

    /// Mueve, redimensiona y retiñe la gota sin reconstruir: color del
    /// tinte, radios, tamaño y posición. Quieta no toca nada.
    pub(crate) fn update_liquid(&self, panel: &Panel) -> Result<()> {
        let bounds = panel.bounds;
        let tint_key = (
            panel.tint.red,
            panel.tint.green,
            panel.tint.blue,
            panel.tint.alpha,
        );
        let outline = outline_size(panel);
        let radius_changed = self.last_liquid_radius.get() != panel.corner_radius;
        let tint_changed = self.last_liquid_tint.get() != tint_key;
        if self.last_offset.get() == (bounds.x, bounds.y)
            && self.last_size.get() == (bounds.width, bounds.height)
            && self.last_outline.get() == outline
            && !tint_changed
            && !radius_changed
        {
            return Ok(());
        }
        self.last_offset.set((bounds.x, bounds.y));
        self.last_size.set((bounds.width, bounds.height));
        self.last_outline.set(outline);
        self.last_liquid_tint.set(tint_key);
        self.last_liquid_radius.set(panel.corner_radius);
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
        // El trazo se centra en el contorno: mismo recorte que al crear.
        let inset = panel.border_width / 2.0;
        self.tint_outline
            .SetOffset(Vector2 { X: inset, Y: inset })?;
        self.tint_outline.SetSize(Vector2 {
            X: outline.0,
            Y: outline.1,
        })?;
        let inner = rounded_inner_radius(panel);
        self.tint_outline
            .SetCornerRadius(Vector2 { X: inner, Y: inner })?;
        // Tinte actual de la gota: solo cambia su color, sin reconstruir.
        let shapes = self.tint.Shapes()?;
        if let Ok(shape) = shapes.GetAt(0) {
            let sprite: CompositionSpriteShape = shape.cast()?;
            if let Ok(fill) = sprite.FillBrush()
                && let Ok(color) = fill.cast::<CompositionColorBrush>()
            {
                color.SetColor(windows_color(panel.tint))?;
            }
        }
        Ok(())
    }
}

/// Radio interior del tinte (esquina menos medio borde), sin negativos.
fn rounded_inner_radius(panel: &Panel) -> f32 {
    (panel.corner_radius - panel.border_width / 2.0).max(0.0)
}
