//! Cristal fundido: varias piezas como un solo contorno libre.
//!
//! Un `FluidLayer` se crea una vez por fusión y se reutiliza: por fotograma
//! solo se rehace la geometría D2D (`SetPath`), el color del tinte y el
//! tamaño si cambian. El aspecto (tinte, brillo y filo) es el mismo que el de
//! una pieza suelta (`tile_visual` con `edge_brush` y `sheen_brush`).

use std::cell::Cell;

use dokka_scene::{Color, FusedGlass, GlassSource, Shadow};
use windows::UI::Composition::{
    CompositionColorBrush, CompositionPathGeometry, CompositionSpriteShape, Compositor,
    ContainerVisual, ShapeVisual, SpriteVisual,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1CreateFactory, ID2D1Factory,
};
use windows::core::Result;
use windows_numerics::{Vector2, Vector3};

use crate::fluid_path::{build_contour, composition_path, fluid_extent};
use crate::fluid_shadow::FluidShadow;
use crate::liquid_layer::liquid_glass_brush;
use crate::tile_brushes::{edge_brush, sheen_brush};
use crate::windows_color::windows_color;

/// Un cristal fundido: cristal, tinte, brillo y filo con el mismo contorno.
pub(crate) struct FluidLayer {
    factory: ID2D1Factory,
    geometry: CompositionPathGeometry,
    glass: SpriteVisual,
    tint: ShapeVisual,
    tint_fill: CompositionColorBrush,
    edge: CompositionSpriteShape,
    sheen: CompositionSpriteShape,
    shadow: Option<FluidShadow>,
    outlines: Vec<Vec<(f32, f32)>>,
    tint_color: Color,
    border: Color,
    border_width: f32,
    source: GlassSource,
    extent: (f32, f32),
    visible: Cell<bool>,
}

impl FluidLayer {
    /// Crea el fluido una sola vez: cristal con recorte geométrico, tinte,
    /// filo y brillo con la misma geometría, y una sombra única.
    pub(crate) fn add(
        compositor: &Compositor,
        parent: &ContainerVisual,
        fused: &FusedGlass,
        shadow: Option<Shadow>,
    ) -> Result<Self> {
        // SAFETY: la factoría solo se usa en este hilo para geometría 2D.
        let factory: ID2D1Factory =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let contour = build_contour(&factory, &fused.outlines)?;
        let geometry = compositor.CreatePathGeometryWithPath(&composition_path(&contour)?)?;
        let extent = fluid_extent(&fused.outlines, fused.look.border_width, shadow)
            .ok_or_else(windows::core::Error::from_thread)?;
        let size = Vector2 {
            X: extent.0,
            Y: extent.1,
        };
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetBrush(&liquid_glass_brush(compositor, fused.source)?)?;
        glass.SetClip(&compositor.CreateGeometricClipWithGeometry(&geometry)?)?;
        glass.SetOffset(Vector3::default())?;
        glass.SetSize(size)?;
        // Tinte, filo y brillo con la misma geometría, en el orden de
        // `tile_visual`: el brillo va encima del filo.
        let tint_fill = compositor.CreateColorBrushWithColor(windows_color(fused.look.tint))?;
        let shape = compositor.CreateSpriteShapeWithGeometry(&geometry)?;
        shape.SetFillBrush(&tint_fill)?;
        let edge = compositor.CreateSpriteShapeWithGeometry(&geometry)?;
        edge.SetStrokeBrush(&edge_brush(compositor, fused.look.border)?)?;
        edge.SetStrokeThickness(fused.look.border_width)?;
        let sheen = compositor.CreateSpriteShapeWithGeometry(&geometry)?;
        sheen.SetFillBrush(&sheen_brush(compositor, fused.look.border)?)?;
        let tint = compositor.CreateShapeVisual()?;
        let shapes = tint.Shapes()?;
        shapes.Append(&shape)?;
        shapes.Append(&edge)?;
        shapes.Append(&sheen)?;
        tint.SetOffset(Vector3::default())?;
        tint.SetSize(size)?;
        // La sombra va debajo; si falla, se ve sin ella.
        let shadow_layer = match shadow {
            Some(spec) => FluidShadow::add(
                compositor,
                &factory,
                &geometry,
                &fused.outlines,
                &spec,
                extent,
            )
            .ok(),
            None => None,
        };
        let children = parent.Children()?;
        if let Some(layer) = &shadow_layer {
            children.InsertAtTop(layer.visual())?;
        }
        children.InsertAtTop(&glass)?;
        children.InsertAtTop(&tint)?;
        Ok(Self {
            factory,
            geometry,
            glass,
            tint,
            tint_fill,
            edge,
            sheen,
            shadow: shadow_layer,
            outlines: fused.outlines.clone(),
            tint_color: fused.look.tint,
            border: fused.look.border,
            border_width: fused.look.border_width,
            source: fused.source,
            extent,
            visible: Cell::new(true),
        })
    }

    /// Nueva geometría y `SetPath` si el contorno cambió; color del tinte y
    /// tamaño si cambian. Contorno y aspecto quietos no tocan nada.
    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        fused: &FusedGlass,
        shadow: Option<Shadow>,
    ) -> Result<()> {
        let extent = fluid_extent(&fused.outlines, fused.look.border_width, shadow)
            .ok_or_else(windows::core::Error::from_thread)?;
        let contour = if self.outlines != fused.outlines {
            Some(build_contour(&self.factory, &fused.outlines)?)
        } else {
            None
        };
        if let Some(geometry) = &contour {
            self.geometry.SetPath(&composition_path(geometry)?)?;
        }
        if self.extent != extent {
            let size = Vector2 {
                X: extent.0,
                Y: extent.1,
            };
            self.glass.SetSize(size)?;
            self.tint.SetSize(size)?;
            if let Some(layer) = &mut self.shadow {
                layer.set_extent(extent)?;
            }
            self.extent = extent;
        }
        if self.tint_color != fused.look.tint {
            self.tint_fill.SetColor(windows_color(fused.look.tint))?;
            self.tint_color = fused.look.tint;
        }
        if self.border != fused.look.border || self.border_width != fused.look.border_width {
            self.edge
                .SetStrokeBrush(&edge_brush(compositor, fused.look.border)?)?;
            self.edge.SetStrokeThickness(fused.look.border_width)?;
            self.sheen
                .SetFillBrush(&sheen_brush(compositor, fused.look.border)?)?;
            self.border = fused.look.border;
            self.border_width = fused.look.border_width;
        }
        if self.source != fused.source {
            self.glass
                .SetBrush(&liquid_glass_brush(compositor, fused.source)?)?;
            self.source = fused.source;
        }
        // La sombra existe o no desde la creación (`tile_shadow` no cambia sin
        // reconstruir): aquí solo se actualiza la que hay.
        if let (Some(layer), Some(spec)) = (self.shadow.as_mut(), shadow) {
            if let Some(geometry) = &contour {
                layer.rebuild_clip(&self.factory, geometry, &fused.outlines, &spec)?;
            }
            layer.update_style(&spec)?;
        }
        if contour.is_some() {
            self.outlines = fused.outlines.clone();
        }
        Ok(())
    }

    /// Muestra u oculta el fluido (lo mejor posible).
    pub(crate) fn set_visible(&self, visible: bool) {
        if self.visible.get() == visible {
            return;
        }
        let _ = self.glass.SetIsVisible(visible);
        let _ = self.tint.SetIsVisible(visible);
        if let Some(layer) = &self.shadow {
            layer.set_visible(visible);
        }
        self.visible.set(visible);
    }
}
