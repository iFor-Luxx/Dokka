//! Sombra única del cristal fundido, con su mismo contorno.
//!
//! Como `ShadowLayer` pero con geometría libre: la máscara es la forma del
//! contorno (compartida con el cristal y el tinte) y el recorte es el
//! rectángulo exterior menos el contorno. Si no se puede crear, el fluido se
//! ve sin ella.

use dokka_scene::Shadow;
use windows::UI::Color;
use windows::UI::Composition::{
    CompositionPathGeometry, CompositionVisualSurface, Compositor, DropShadow, ShapeVisual,
    SpriteVisual,
};
use windows::Win32::Graphics::Direct2D::{ID2D1Factory, ID2D1Geometry};
use windows::core::Result;
use windows_numerics::{Vector2, Vector3};

use crate::fluid_path::{build_contour, build_shadow_clip, composition_path};
use crate::shadow_layer::shadow_margin;
use crate::windows_color::windows_color;

/// Sombra del compositor para un fluido, sin tapar su interior.
pub(crate) struct FluidShadow {
    visual: SpriteVisual,
    drop: DropShadow,
    mask_visual: ShapeVisual,
    mask_surface: CompositionVisualSurface,
    clip_geometry: CompositionPathGeometry,
    shadow: Shadow,
}

impl FluidShadow {
    /// Crea la sombra bajo el cristal del fluido (no la inserta: la inserta
    /// el fluido junto a su cristal para quedar en orden).
    pub(crate) fn add(
        compositor: &Compositor,
        factory: &ID2D1Factory,
        contour: &CompositionPathGeometry,
        outlines: &[Vec<(f32, f32)>],
        shadow: &Shadow,
        extent: (f32, f32),
    ) -> Result<Self> {
        let size = Vector2 {
            X: extent.0,
            Y: extent.1,
        };
        let mask_shape = compositor.CreateSpriteShapeWithGeometry(contour)?;
        mask_shape.SetFillBrush(&compositor.CreateColorBrushWithColor(Color {
            A: 255,
            R: 255,
            G: 255,
            B: 255,
        })?)?;
        let mask_visual = compositor.CreateShapeVisual()?;
        mask_visual.Shapes()?.Append(&mask_shape)?;
        mask_visual.SetOffset(Vector3::default())?;
        mask_visual.SetSize(size)?;
        let mask_surface = compositor.CreateVisualSurface()?;
        mask_surface.SetSourceVisual(&mask_visual)?;
        mask_surface.SetSourceSize(size)?;
        let drop = compositor.CreateDropShadow()?;
        drop.SetColor(windows_color(shadow.color))?;
        drop.SetBlurRadius(shadow.blur)?;
        drop.SetOffset(Vector3 {
            X: shadow.offset.0,
            Y: shadow.offset.1,
            Z: 0.0,
        })?;
        drop.SetOpacity(1.0)?;
        drop.SetMask(&compositor.CreateSurfaceBrushWithSurface(&mask_surface)?)?;
        let contour_d2d = build_contour(factory, outlines)?;
        let clip_d2d = build_shadow_clip(factory, &contour_d2d, outlines, shadow_margin(shadow))?;
        let clip_geometry = compositor.CreatePathGeometryWithPath(&composition_path(&clip_d2d)?)?;
        let visual = compositor.CreateSpriteVisual()?;
        visual.SetOffset(Vector3::default())?;
        visual.SetSize(size)?;
        visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&clip_geometry)?)?;
        visual.SetShadow(&drop)?;
        Ok(Self {
            visual,
            drop,
            mask_visual,
            mask_surface,
            clip_geometry,
            shadow: *shadow,
        })
    }

    /// Visual para que el fluido lo inserte bajo su cristal.
    pub(crate) fn visual(&self) -> &SpriteVisual {
        &self.visual
    }

    /// Solo color, desenfoque o desplazamiento si cambian.
    pub(crate) fn update_style(&mut self, shadow: &Shadow) -> Result<()> {
        if self.shadow.color != shadow.color {
            self.drop.SetColor(windows_color(shadow.color))?;
        }
        if self.shadow.blur != shadow.blur {
            self.drop.SetBlurRadius(shadow.blur)?;
        }
        if self.shadow.offset != shadow.offset {
            self.drop.SetOffset(Vector3 {
                X: shadow.offset.0,
                Y: shadow.offset.1,
                Z: 0.0,
            })?;
        }
        self.shadow = *shadow;
        Ok(())
    }

    /// Rehace el recorte exterior menos el contorno nuevo.
    pub(crate) fn rebuild_clip(
        &mut self,
        factory: &ID2D1Factory,
        contour: &ID2D1Geometry,
        outlines: &[Vec<(f32, f32)>],
        shadow: &Shadow,
    ) -> Result<()> {
        let clip_d2d = build_shadow_clip(factory, contour, outlines, shadow_margin(shadow))?;
        self.clip_geometry.SetPath(&composition_path(&clip_d2d)?)?;
        Ok(())
    }

    /// Redimensiona la sombra y su máscara sin reconstruir.
    pub(crate) fn set_extent(&mut self, extent: (f32, f32)) -> Result<()> {
        let size = Vector2 {
            X: extent.0,
            Y: extent.1,
        };
        self.visual.SetSize(size)?;
        self.mask_visual.SetSize(size)?;
        self.mask_surface.SetSourceSize(size)?;
        Ok(())
    }

    /// Muestra u oculta la sombra (lo mejor posible).
    pub(crate) fn set_visible(&self, visible: bool) {
        let _ = self.visual.SetIsVisible(visible);
    }
}
