//! Sombra genuina del compositor para un panel de cristal: `SpriteVisual` sin
//! pincel con `DropShadow` enmascarado por la forma vectorial, debajo del
//! cristal y con clip en anillo (geometría D2D combinada). Falla sola.

use dokka_scene::{Panel, Shadow};
use windows::UI::Color;
use windows::UI::Composition::{
    CompositionGeometricClip, CompositionRoundedRectangleGeometry, Compositor, ContainerVisual,
    DropShadow, ShapeVisual, SpriteVisual,
};
use windows::Win32::Graphics::Direct2D::{
    D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1CreateFactory, ID2D1Factory,
};
use windows::core::Result;
use windows_numerics::{Vector2, Vector3};

use crate::shadow_geometry::build_path;
use crate::windows_color::windows_color;

/// Sombra bajo un cristal, con su misma forma redondeada y sin tapar dentro.
pub(crate) struct ShadowLayer {
    visual: SpriteVisual,
    drop: DropShadow,
    mask_visual: ShapeVisual,
    mask_geometry: CompositionRoundedRectangleGeometry,
    mask_surface: windows::UI::Composition::CompositionVisualSurface,
    clip: CompositionGeometricClip,
    factory: ID2D1Factory,
    panel: Panel,
    shadow: Shadow,
    occluders: Vec<Panel>,
    margin: f32,
}

impl ShadowLayer {
    /// Crea la sombra bajo el cristal, insertada debajo para no taparlo.
    /// `occluders` son los paneles vecinos que la sombra no debe oscurecer.
    pub(crate) fn add(
        compositor: &Compositor,
        parent: &ContainerVisual,
        panel: &Panel,
        shadow: &Shadow,
        occluders: &[Panel],
    ) -> Result<Self> {
        if panel.bounds.width <= 0.0 || panel.bounds.height <= 0.0 {
            return Err(windows::core::Error::from_thread());
        }
        // SAFETY: la factoría solo se usa en este hilo para geometría 2D.
        let factory: ID2D1Factory =
            unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
        let margin = shadow_margin(shadow);
        let occluders = nearby(panel, occluders, margin);
        let path_geometry = build_path(compositor, &factory, panel, &occluders, margin)?;
        let mask_geometry = compositor.CreateRoundedRectangleGeometry()?;
        mask_geometry.SetCornerRadius(Vector2 {
            X: panel.corner_radius,
            Y: panel.corner_radius,
        })?;
        mask_geometry.SetSize(Vector2 {
            X: panel.bounds.width,
            Y: panel.bounds.height,
        })?;
        let mask_shape = compositor.CreateSpriteShapeWithGeometry(&mask_geometry)?;
        let white = compositor.CreateColorBrushWithColor(Color {
            A: 255,
            R: 255,
            G: 255,
            B: 255,
        })?;
        mask_shape.SetFillBrush(&white)?;
        let mask_visual = compositor.CreateShapeVisual()?;
        mask_visual.Shapes()?.Append(&mask_shape)?;
        mask_visual.SetSize(Vector2 {
            X: panel.bounds.width,
            Y: panel.bounds.height,
        })?;
        let mask_surface = compositor.CreateVisualSurface()?;
        mask_surface.SetSourceVisual(&mask_visual)?;
        mask_surface.SetSourceSize(Vector2 {
            X: panel.bounds.width,
            Y: panel.bounds.height,
        })?;
        let mask_brush = compositor.CreateSurfaceBrushWithSurface(&mask_surface)?;
        let drop = compositor.CreateDropShadow()?;
        drop.SetColor(windows_color(shadow.color))?;
        drop.SetBlurRadius(shadow.blur)?;
        drop.SetOffset(Vector3 {
            X: shadow.offset.0,
            Y: shadow.offset.1,
            Z: 0.0,
        })?;
        drop.SetOpacity(1.0)?;
        drop.SetMask(&mask_brush)?;
        let clip = compositor.CreateGeometricClipWithGeometry(&path_geometry)?;
        let visual = compositor.CreateSpriteVisual()?;
        visual.SetOffset(Vector3 {
            X: panel.bounds.x,
            Y: panel.bounds.y,
            Z: 0.0,
        })?;
        visual.SetSize(Vector2 {
            X: panel.bounds.width,
            Y: panel.bounds.height,
        })?;
        visual.SetClip(&clip)?;
        visual.SetShadow(&drop)?;
        parent.Children()?.InsertAtBottom(&visual)?;
        Ok(Self {
            visual,
            drop,
            mask_visual,
            mask_geometry,
            mask_surface,
            clip,
            factory,
            panel: *panel,
            shadow: *shadow,
            occluders,
            margin,
        })
    }

    /// Mueve y redimensiona sin reconstruir; solo rehace el clip si cambia la
    /// forma y solo toca el color, el desenfoque o el desplazamiento si cambian.
    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        panel: &Panel,
        shadow: &Shadow,
        occluders: &[Panel],
    ) -> Result<()> {
        self.visual.SetOffset(Vector3 {
            X: panel.bounds.x,
            Y: panel.bounds.y,
            Z: 0.0,
        })?;
        // Mover no cambia la máscara: tocarla cada fotograma obligaría a
        // regenerar el desenfoque. Solo se reajusta si cambió el tamaño o el radio.
        let resized = self.panel.bounds.width != panel.bounds.width
            || self.panel.bounds.height != panel.bounds.height
            || self.panel.corner_radius != panel.corner_radius;
        if resized {
            let size = Vector2 {
                X: panel.bounds.width,
                Y: panel.bounds.height,
            };
            self.visual.SetSize(size)?;
            self.mask_visual.SetSize(size)?;
            self.mask_geometry.SetSize(size)?;
            self.mask_geometry.SetCornerRadius(Vector2 {
                X: panel.corner_radius,
                Y: panel.corner_radius,
            })?;
            self.mask_surface.SetSourceSize(size)?;
        }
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
        let margin = shadow_margin(shadow);
        let near = nearby(panel, occluders, margin);
        // El recorte va en coordenadas del propio panel: si el panel y sus
        // vecinos se mueven juntos no hay que rehacerlo.
        if same_surroundings(&self.panel, &self.occluders, panel, &near) && self.margin == margin {
            self.shadow = *shadow;
            return Ok(());
        }
        let path_geometry = build_path(compositor, &self.factory, panel, &near, margin)?;
        self.clip.SetGeometry(&path_geometry)?;
        self.panel = *panel;
        self.shadow = *shadow;
        self.occluders = near;
        self.margin = margin;
        Ok(())
    }
}

/// Todas las piezas menos la `index`: lo que su sombra debe excluir.
pub(crate) fn others_of(tiles: &[Panel], index: usize) -> Vec<Panel> {
    tiles
        .iter()
        .enumerate()
        .filter(|(other, _)| *other != index)
        .map(|(_, other)| *other)
        .collect()
}

/// Aire alrededor del panel donde cabe el difuminado más el desplazamiento.
fn shadow_margin(shadow: &Shadow) -> f32 {
    (shadow.blur + shadow.offset.0.abs().max(shadow.offset.1.abs()) + 4.0).ceil()
}

/// Vecinos que la sombra puede tocar: solo los que caen dentro de su margen.
/// Los demás no cambian el recorte y no cuestan nada.
fn nearby(panel: &Panel, others: &[Panel], margin: f32) -> Vec<Panel> {
    let area = panel.bounds;
    others
        .iter()
        .filter(|other| {
            let b = other.bounds;
            b.x < area.x + area.width + margin
                && b.x + b.width > area.x - margin
                && b.y < area.y + area.height + margin
                && b.y + b.height > area.y - margin
        })
        .copied()
        .collect()
}

/// `true` si el recorte (forma del panel y vecinos vistos desde su esquina)
/// sigue igual aunque todo se haya movido junto.
fn same_surroundings(old: &Panel, old_near: &[Panel], new: &Panel, new_near: &[Panel]) -> bool {
    let same_size = old.bounds.width == new.bounds.width
        && old.bounds.height == new.bounds.height
        && old.corner_radius == new.corner_radius;
    same_size
        && old_near.len() == new_near.len()
        && old_near.iter().zip(new_near).all(|(a, b)| {
            a.bounds.x - old.bounds.x == b.bounds.x - new.bounds.x
                && a.bounds.y - old.bounds.y == b.bounds.y - new.bounds.y
                && a.bounds.width == b.bounds.width
                && a.bounds.height == b.bounds.height
                && a.corner_radius == b.corner_radius
        })
}
