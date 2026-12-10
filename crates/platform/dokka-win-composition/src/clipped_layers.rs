//! Lista recortada sobre el `overlay`, como las apps del volumen.
//!
//! Un contenedor con recorte a `area` (encima del `overlay` y debajo de las
//! gotas): al desplegarse crece por fotogramas sin reconstruir el resto. Si
//! falla, solo ella se pierde.

use dokka_scene::{ClippedPieces, Icon, Panel, Rect, Text};
use windows::UI::Composition::{Compositor, ContainerVisual, RectangleClip};
use windows::core::Result;
use windows_numerics::Vector3;

use crate::icon_layer::IconLayer;
use crate::painter::Painter;
use crate::panel_layer::PanelLayer;
use crate::text_layer::TextLayer;

/// Capas de la lista recortada.
pub(crate) struct ClippedLayers {
    container: ContainerVisual,
    clip: RectangleClip,
    flats: Vec<PanelLayer>,
    texts: Vec<TextLayer>,
    icons: Vec<IconLayer>,
}

impl ClippedLayers {
    pub(crate) fn add(
        compositor: &Compositor,
        painter: &Painter,
        parent: &ContainerVisual,
        clipped: &ClippedPieces,
    ) -> Result<Self> {
        let container = compositor.CreateContainerVisual()?;
        parent.Children()?.InsertAtTop(&container)?;
        let clip = compositor.CreateRectangleClip()?;
        container.SetClip(&clip)?;
        let mut layers = Self {
            container,
            clip,
            flats: Vec::new(),
            texts: Vec::new(),
            icons: Vec::new(),
        };
        layers.rebuild(compositor, painter, clipped)?;
        layers.place(clipped.area)?;
        Ok(layers)
    }

    /// `true` si basta con actualizar: misma cantidad de piezas. El área
    /// cambia por fotogramas al desplegarse y la aplica `update`.
    pub(crate) fn matches(&self, clipped: &ClippedPieces) -> bool {
        self.flats.len() == clipped.flats.len()
            && self.texts.len() == clipped.texts.len()
            && self.icons.len() == clipped.icons.len()
    }

    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        painter: &Painter,
        clipped: &ClippedPieces,
    ) -> Result<()> {
        if !self.matches(clipped) {
            return Err(windows::core::Error::from_thread());
        }
        self.place(clipped.area)?;
        let area = clipped.area;
        for (layer, panel) in self.flats.iter().zip(&clipped.flats) {
            layer.update(&relative_panel(panel, area))?;
        }
        for (layer, text) in self.texts.iter_mut().zip(&clipped.texts) {
            layer.update(compositor, painter, &relative_text(text, area))?;
        }
        for (layer, icon) in self.icons.iter_mut().zip(&clipped.icons) {
            layer.update(compositor, painter, &relative_icon(icon, area))?;
        }
        Ok(())
    }

    fn rebuild(
        &mut self,
        compositor: &Compositor,
        painter: &Painter,
        clipped: &ClippedPieces,
    ) -> Result<()> {
        self.flats = clipped
            .flats
            .iter()
            .map(|panel| {
                PanelLayer::add_flat(
                    compositor,
                    &self.container,
                    &relative_panel(panel, clipped.area),
                )
            })
            .collect::<Result<_>>()?;
        self.texts = clipped
            .texts
            .iter()
            .map(|_| TextLayer::add(compositor, &self.container))
            .collect::<Result<_>>()?;
        self.icons = clipped
            .icons
            .iter()
            .map(|icon| {
                IconLayer::add(
                    compositor,
                    painter,
                    &self.container,
                    &relative_icon(icon, clipped.area),
                )
            })
            .collect::<Result<_>>()?;
        Ok(())
    }

    fn place(&self, area: Rect) -> Result<()> {
        self.container.SetOffset(Vector3 {
            X: area.x,
            Y: area.y,
            Z: 0.0,
        })?;
        self.clip.SetRight(area.width.max(0.0))?;
        self.clip.SetBottom(area.height.max(0.0))?;
        let zero = windows_numerics::Vector2 { X: 0.0, Y: 0.0 };
        self.clip.SetTopLeftRadius(zero)?;
        self.clip.SetTopRightRadius(zero)?;
        self.clip.SetBottomLeftRadius(zero)?;
        self.clip.SetBottomRightRadius(zero)?;
        Ok(())
    }
}

fn relative_panel(panel: &Panel, area: Rect) -> Panel {
    Panel {
        bounds: Rect {
            x: panel.bounds.x - area.x,
            y: panel.bounds.y - area.y,
            width: panel.bounds.width,
            height: panel.bounds.height,
        },
        ..*panel
    }
}

fn relative_text(text: &Text, area: Rect) -> Text {
    Text {
        x: text.x - area.x,
        center_y: text.center_y - area.y,
        ..text.clone()
    }
}

fn relative_icon(icon: &Icon, area: Rect) -> Icon {
    Icon {
        x: icon.x - area.x,
        y: icon.y - area.y,
        ..icon.clone()
    }
}
