use dokka_scene::{DRAWING_SIDE, Icon, IconImage};
use windows::UI::Composition::{Compositor, ContainerVisual, SpriteVisual, Visual};
use windows::core::{Interface, Result};
use windows_numerics::{Vector2, Vector3};

use crate::paint_drawing::{DRAWING_BLEED, drawing_span};
use crate::painter::Painter;
use crate::windows_color::windows_color;

/// Icono ya pintado; solo se repinta si cambia su imagen.
pub(crate) struct IconLayer {
    visual: Visual,
    /// Presente cuando el icono tiene imagen propia.
    sprite: Option<SpriteVisual>,
    image: Option<IconImage>,
    base_side: f32,
    /// Último sitio y escala aplicados: quieto no toca nada.
    last_offset: Option<(f32, f32)>,
    last_scale: Option<f32>,
}

impl IconLayer {
    pub(crate) fn add(
        compositor: &Compositor,
        painter: &Painter,
        parent: &ContainerVisual,
        icon: &Icon,
    ) -> Result<Self> {
        // La base nunca baja de 1: un icono de la entrada nace diminuto
        // (o de tamaño 0) y debe pintarse a tamaño completo para no salir
        // borroso al crecer ni dividir por cero. El tamaño del visual es
        // la base, así lo mostrado (base × escala) coincide con el hueco.
        // Con dibujo propio el visual aloja además el aire anti-recorte de
        // la superficie: el contenido (0..DRAWING_SIDE) sigue ocupando la
        // base dentro de él y el tamaño visible no cambia.
        let base_side = icon.side.max(1.0);
        let size = Vector2 {
            X: base_side,
            Y: base_side,
        };
        let span = drawing_span() / DRAWING_SIDE;
        let mut visual_size = size;
        let (visual, sprite): (Visual, _) = match &icon.image {
            Some(image) => {
                let sprite = compositor.CreateSpriteVisual()?;
                let surface = painter.paint(image, icon.side)?;
                sprite.SetBrush(&compositor.CreateSurfaceBrushWithSurface(&surface)?)?;
                visual_size = Vector2 {
                    X: base_side * span,
                    Y: base_side * span,
                };
                (sprite.cast()?, Some(sprite))
            }
            None => (placeholder(compositor, icon, size)?, None),
        };
        visual.SetSize(visual_size)?;
        parent.Children()?.InsertAtTop(&visual)?;
        Ok(Self {
            visual,
            sprite,
            image: icon.image.clone(),
            base_side,
            last_offset: None,
            last_scale: None,
        })
    }

    /// `true` si el icono puede actualizarse sin crear la capa de nuevo.
    pub(crate) fn accepts(&self, icon: &Icon) -> bool {
        self.image.is_some() == icon.image.is_some()
    }

    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        painter: &Painter,
        icon: &Icon,
    ) -> Result<()> {
        self.set_visible(true)?;
        if let (Some(sprite), Some(old), Some(new)) = (&self.sprite, &self.image, &icon.image)
            && !old.is_same(new)
        {
            let surface = painter.paint(new, icon.side)?;
            sprite.SetBrush(&compositor.CreateSurfaceBrushWithSurface(&surface)?)?;
            self.image = Some(new.clone());
        }
        let scale = icon.side / self.base_side;
        // El aire anti-recorte desplaza el origen del visual: el contenido
        // empieza `shift` a la derecha y abajo de su esquina, así cae en el
        // hueco con el mismo tamaño y posición que antes.
        let shift = icon.side * DRAWING_BLEED / DRAWING_SIDE;
        let offset = (icon.x - shift, icon.y - shift);
        // El icono quieto no se toca: cada ajuste obliga a componer.
        if self.last_offset != Some(offset) || self.last_scale != Some(scale) {
            self.visual.SetScale(Vector3 {
                X: scale,
                Y: scale,
                Z: 1.0,
            })?;
            self.visual.SetOffset(Vector3 {
                X: offset.0,
                Y: offset.1,
                Z: 0.0,
            })?;
            self.last_offset = Some(offset);
            self.last_scale = Some(scale);
        }
        Ok(())
    }

    /// Oculta o muestra sin destruir la capa, conservando el orden de pintado.
    pub(crate) fn set_visible(&self, visible: bool) -> Result<()> {
        self.visual.SetIsVisible(visible)
    }
}

fn placeholder(compositor: &Compositor, icon: &Icon, size: Vector2) -> Result<Visual> {
    let outline = compositor.CreateRoundedRectangleGeometry()?;
    outline.SetSize(size)?;
    outline.SetCornerRadius(Vector2 {
        X: icon.placeholder_radius,
        Y: icon.placeholder_radius,
    })?;
    let shape = compositor.CreateSpriteShapeWithGeometry(&outline)?;
    shape.SetFillBrush(&compositor.CreateColorBrushWithColor(windows_color(icon.placeholder))?)?;
    let layer = compositor.CreateShapeVisual()?;
    layer.Shapes()?.Append(&shape)?;
    layer.cast()
}
