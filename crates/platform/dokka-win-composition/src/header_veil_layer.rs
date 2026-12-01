//! Cabecera de Preferencias sobre un desenfoque progresivo, estilo Tahoe.
//!
//! Entre el contenido y la cabecera va un `GradualBlurLayer`; la píldora y el
//! título van por encima, nítidos. Se crea una vez y solo se actualiza si
//! cambia. Solo Preferencias.

use dokka_scene::{HeaderVeil, Panel};
use windows::UI::Composition::{CompositionRoundedRectangleGeometry, Compositor, ContainerVisual};
use windows::core::Result;

use crate::divider_layer::DividerLayer;
use crate::gradual_blur_layer::GradualBlurLayer;
use crate::header_veil_paint::window_clip_of;
use crate::icon_layer::IconLayer;
use crate::painter::Painter;
use crate::panel_layer::PanelLayer;
use crate::scene_layers::{PanelStyle, panel_style_of};
use crate::text_layer::TextLayer;

/// Franja entre el contenido y la cabecera, con su primer plano por encima.
pub(crate) struct HeaderVeilLayer {
    blur: GradualBlurLayer,
    /// Franjas de desenfoque adicionales y su forma.
    extra_blurs: Vec<GradualBlurLayer>,
    extra_styles: Vec<BlurStyle>,
    /// `true` si el fallo ya se escribió en consola: no se repite.
    warned: bool,
    veil_clip_geometry: CompositionRoundedRectangleGeometry,
    content_clip_geometry: CompositionRoundedRectangleGeometry,
    panels: Vec<PanelLayer>,
    panel_styles: Vec<PanelStyle>,
    flats: Vec<PanelLayer>,
    flat_styles: Vec<PanelStyle>,
    dividers: Vec<DividerLayer>,
    icons: Vec<IconLayer>,
    texts: Vec<TextLayer>,
    /// Lo que obliga a reconstruir el desenfoque si cambia.
    style: BlurStyle,
}

impl HeaderVeilLayer {
    /// Crea la franja sobre el contenido y su cabecera por encima. El
    /// contenido queda recortado a la ventana redondeada para no pintar en
    /// el aire de la sombra ni fuera de ella.
    pub(crate) fn add(
        compositor: &Compositor,
        painter: &Painter,
        holder: &ContainerVisual,
        content: &ContainerVisual,
        window: &Panel,
        veil: &HeaderVeil,
    ) -> Result<Self> {
        let children = holder.Children()?;
        let veil_visual = compositor.CreateContainerVisual()?;
        children.InsertAtTop(&veil_visual)?;
        let header = compositor.CreateContainerVisual()?;
        children.InsertAtTop(&header)?;
        let veil_clip_geometry = compositor.CreateRoundedRectangleGeometry()?;
        veil_visual.SetClip(&compositor.CreateGeometricClipWithGeometry(&veil_clip_geometry)?)?;
        let content_clip_geometry = compositor.CreateRoundedRectangleGeometry()?;
        content.SetClip(&compositor.CreateGeometricClipWithGeometry(&content_clip_geometry)?)?;
        // El desenfoque cuelga antes que la cabecera para quedar debajo.
        let (blur, mut failure) = GradualBlurLayer::create(compositor, &veil_visual, &veil.blur)?;
        let mut extra_blurs = Vec::with_capacity(veil.extra_blurs.len());
        for extra in &veil.extra_blurs {
            let (layer, extra_failure) = GradualBlurLayer::create(compositor, &veil_visual, extra)?;
            extra_blurs.push(layer);
            if failure.is_none() {
                failure = extra_failure;
            }
        }
        let mut layer = Self {
            blur,
            extra_blurs,
            extra_styles: veil.extra_blurs.iter().map(blur_style_of).collect(),
            warned: false,
            veil_clip_geometry,
            content_clip_geometry,
            panels: Vec::with_capacity(veil.panels.len()),
            panel_styles: veil.panels.iter().map(panel_style_of).collect(),
            flats: Vec::with_capacity(veil.flats.len()),
            flat_styles: veil.flats.iter().map(panel_style_of).collect(),
            dividers: Vec::with_capacity(veil.dividers.len()),
            icons: Vec::with_capacity(veil.icons.len()),
            texts: Vec::with_capacity(veil.texts.len()),
            style: veil_style_of(veil),
        };
        for panel in &veil.panels {
            layer
                .panels
                .push(PanelLayer::add(compositor, &header, panel)?);
        }
        for panel in &veil.flats {
            layer
                .flats
                .push(PanelLayer::add_flat(compositor, &header, panel)?);
        }
        for divider in &veil.dividers {
            layer
                .dividers
                .push(DividerLayer::add(compositor, &header, divider)?);
        }
        for icon in &veil.icons {
            layer
                .icons
                .push(IconLayer::add(compositor, painter, &header, icon)?);
        }
        for _ in &veil.texts {
            layer.texts.push(TextLayer::add(compositor, &header)?);
        }
        if let Some(error) = failure {
            layer.warn_once(&format!("al crear el efecto: {error}"));
        }
        layer.update(compositor, painter, window, veil)?;
        Ok(layer)
    }

    /// `true` si basta actualizar: mismo desenfoque y piezas.
    pub(crate) fn matches(&self, veil: &HeaderVeil) -> bool {
        self.style == veil_style_of(veil)
            && self.extra_styles.len() == veil.extra_blurs.len()
            && self
                .extra_styles
                .iter()
                .zip(&veil.extra_blurs)
                .all(|(style, blur)| *style == blur_style_of(blur))
            && self.panels.len() == veil.panels.len()
            && self
                .panel_styles
                .iter()
                .zip(&veil.panels)
                .all(|(style, panel)| *style == panel_style_of(panel))
            && self.flats.len() == veil.flats.len()
            && self
                .flat_styles
                .iter()
                .zip(&veil.flats)
                .all(|(style, panel)| *style == panel_style_of(panel))
            && self.dividers.len() == veil.dividers.len()
            && self.icons.len() == veil.icons.len()
            && self
                .icons
                .iter()
                .zip(&veil.icons)
                .all(|(layer, icon)| layer.accepts(icon))
            && self.texts.len() == veil.texts.len()
    }

    /// Mueve y redimensiona la franja, ajusta su intensidad y coloca la
    /// cabecera, sin reconstruir.
    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        painter: &Painter,
        window: &Panel,
        veil: &HeaderVeil,
    ) -> Result<()> {
        window_clip_of(&self.veil_clip_geometry, window)?;
        window_clip_of(&self.content_clip_geometry, window)?;
        self.blur.update(&veil.blur)?;
        for (layer, blur) in self.extra_blurs.iter_mut().zip(&veil.extra_blurs) {
            layer.update(blur)?;
        }
        for (layer, panel) in self.panels.iter().zip(&veil.panels) {
            layer.update(panel)?;
        }
        for (layer, panel) in self.flats.iter().zip(&veil.flats) {
            layer.update(panel)?;
        }
        for (layer, divider) in self.dividers.iter().zip(&veil.dividers) {
            layer.update(divider)?;
        }
        for (layer, icon) in self.icons.iter_mut().zip(&veil.icons) {
            layer.update(compositor, painter, icon)?;
        }
        for (layer, text) in self.texts.iter_mut().zip(&veil.texts) {
            layer.update(compositor, painter, text)?;
        }
        Ok(())
    }

    /// Escribe el fallo del desenfoque una sola vez en consola.
    fn warn_once(&mut self, detail: &str) {
        if !self.warned {
            self.warned = true;
            eprintln!("[dokka-win-composition] franja de Preferencias sin desenfoque ({detail})");
        }
    }
}

/// `true` si la franja reutiliza sus capas: ambas ausentes o misma forma.
pub(crate) fn veil_matches(current: &Option<HeaderVeilLayer>, next: &Option<HeaderVeil>) -> bool {
    match (current, next) {
        (Some(layer), Some(veil)) => layer.matches(veil),
        (None, None) => true,
        _ => false,
    }
}

type BlurStyle = (dokka_scene::Color, u32, u8, dokka_scene::BlurEdge);

/// Lo que obliga a reconstruir el desenfoque si cambia.
fn veil_style_of(veil: &HeaderVeil) -> BlurStyle {
    blur_style_of(&veil.blur)
}

/// Forma de una franja: lo que obliga a reconstruirla si cambia.
fn blur_style_of(blur: &dokka_scene::GradualBlur) -> BlurStyle {
    (
        blur.tint,
        blur.blur_radius.to_bits(),
        blur.layers,
        blur.edge,
    )
}
