//! Pinta el menú compacto mientras cambia de forma, y su flexión al pulsarlo.
//!
//! Traducción de `demos/dropdown_menu/src/compact.rs` de la librería al
//! compositor: el mismo orden y los mismos números. El cristal de contorno
//! libre ya existe (`fluid_layer`); aquí solo se colocan sus contenidos.

use dokka_scene::{DropdownDropMenu, FusedGlass, GlassSource, Panel};
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::core::Result;
use windows_numerics::Vector3;

use crate::fluid_layer::FluidLayer;
use crate::fluid_path::{build_contour, composition_path};
use crate::icon_layer::IconLayer;
use crate::overlay_layers::OverlayLayers;
use crate::painter::Painter;
use windows::Win32::Graphics::Direct2D::{D2D1_FACTORY_TYPE_SINGLE_THREADED, D2D1CreateFactory};

/// Capas de la gota a medio camino: cristal, botón que se apaga, cara que
/// viaja y acciones recortadas. Cuelga de un contenedor propio sobre el
/// `overlay` y la lista recortada. El desenfoque de la cara y de las acciones
/// (`face_blur`, `content_blur`) no se aplica: Composition solo desenfoca la
/// escena entera (`blur_stage`); hacerlo por visual pediría una superficie
/// intermedia por fotograma.
pub(crate) struct DropLayers {
    container: ContainerVisual,
    current: DropdownDropMenu,
}

impl DropLayers {
    pub(crate) fn add(
        compositor: &Compositor,
        painter: &Painter,
        parent: &ContainerVisual,
        drop: &DropdownDropMenu,
    ) -> Result<Self> {
        let container = compositor.CreateContainerVisual()?;
        parent.Children()?.InsertAtTop(&container)?;
        paint(compositor, painter, &container, drop)?;
        flex(&container, drop.trigger, drop.flex)?;
        Ok(Self {
            container,
            current: drop.clone(),
        })
    }

    /// `true` si basta con actualizar: mismo botón y mismo menú (las filas
    /// no cambian de cantidad). El contorno se mueve por fotogramas y lo
    /// aplica `update` sin reconstruir la escena.
    pub(crate) fn matches(&self, drop: &DropdownDropMenu) -> bool {
        self.current.trigger == drop.trigger
            && self.current.menu.panel.bounds == drop.menu.panel.bounds
            && self.current.menu.texts.len() == drop.menu.texts.len()
            && self.current.menu.icons.len() == drop.menu.icons.len()
            && self.current.menu.dividers.len() == drop.menu.dividers.len()
            && self.current.menu.highlight.is_some() == drop.menu.highlight.is_some()
    }

    pub(crate) fn update(
        &mut self,
        compositor: &Compositor,
        painter: &Painter,
        drop: &DropdownDropMenu,
    ) -> Result<()> {
        if !self.matches(drop) {
            return Err(windows::core::Error::from_thread());
        }
        self.container.Children()?.RemoveAll()?;
        paint(compositor, painter, &self.container, drop)?;
        flex(&self.container, drop.trigger, drop.flex)?;
        self.current = drop.clone();
        Ok(())
    }
}

/// Recorta el contenido a la gota: el mismo contorno que el cristal.
fn clip_outline(
    compositor: &Compositor,
    frame: &DropdownDropMenu,
    container: &ContainerVisual,
) -> Result<()> {
    // SAFETY: la factoría solo se usa en este hilo para geometría 2D.
    let factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)? };
    let contour = build_contour(&factory, std::slice::from_ref(&frame.frame.outline))?;
    let geometry = compositor.CreatePathGeometryWithPath(&composition_path(&contour)?)?;
    let clip = compositor.CreateGeometricClipWithGeometry(&geometry)?;
    container.SetClip(&clip)
}

/// Gira alrededor de `center`, como en la librería.
fn lean(container: &ContainerVisual, center: (f32, f32), angle: f32) -> Result<()> {
    container.SetCenterPoint(Vector3 {
        X: center.0,
        Y: center.1,
        Z: 0.0,
    })?;
    container.SetRotationAngle(angle)
}

/// Gira un vector, como el lienzo al aplicar `lean`.
fn rotated(vector: (f32, f32), angle: f32) -> (f32, f32) {
    let (sin, cos) = angle.sin_cos();
    (
        vector.0 * cos - vector.1 * sin,
        vector.0 * sin + vector.1 * cos,
    )
}

/// Contenido del menú dentro de la gota, con su escala y opacidad.
fn content(
    compositor: &Compositor,
    painter: &Painter,
    parent: &ContainerVisual,
    menu: &dokka_scene::Overlay,
    frame: &DropdownDropMenu,
) -> Result<()> {
    // El recorte va en un contenedor quieto: en la librería se recorta a la
    // gota ANTES de girar y escalar las acciones.
    let clipped = compositor.CreateContainerVisual()?;
    parent.Children()?.InsertAtTop(&clipped)?;
    clip_outline(compositor, frame, &clipped)?;
    let holder = compositor.CreateContainerVisual()?;
    clipped.Children()?.InsertAtTop(&holder)?;
    // `add` solo crea las capas: `update` pinta los textos y coloca los iconos.
    OverlayLayers::add(compositor, painter, &holder, menu)?.update(compositor, painter, menu)?;
    lean(&holder, frame.frame.center, frame.frame.lean)?;
    // El lienzo hace `translate(origen) * scale * translate(-límites)` tras
    // girar: el pivote del visual pide el mismo desplazamiento ya girado.
    let bounds = menu.panel.bounds;
    let origin = frame.frame.content_origin;
    let scale = frame.frame.content_scale;
    let shift = (
        (frame.frame.center.0 - bounds.x) * scale + origin.0 - frame.frame.center.0,
        (frame.frame.center.1 - bounds.y) * scale + origin.1 - frame.frame.center.1,
    );
    let offset = rotated(shift, frame.frame.lean);
    holder.SetOffset(Vector3 {
        X: offset.0,
        Y: offset.1,
        Z: 0.0,
    })?;
    holder.SetScale(Vector3 {
        X: scale,
        Y: scale,
        Z: 1.0,
    })?;
    holder.SetOpacity(frame.frame.content_opacity)?;
    Ok(())
}

/// Lo que lleva el botón, viajando con la gota.
fn face_on_the_drop(
    compositor: &Compositor,
    painter: &Painter,
    parent: &ContainerVisual,
    frame: &DropdownDropMenu,
    trigger: dokka_scene::Rect,
) -> Result<()> {
    let holder = compositor.CreateContainerVisual()?;
    parent.Children()?.InsertAtTop(&holder)?;
    IconLayer::add(compositor, painter, &holder, &frame.face)?.update(
        compositor,
        painter,
        &frame.face,
    )?;
    lean(&holder, frame.frame.center, frame.frame.lean)?;
    let middle = (
        trigger.x + trigger.width / 2.0,
        trigger.y + trigger.height / 2.0,
    );
    let shift = (
        (frame.frame.center.0 - middle.0) * frame.frame.face_scale,
        (frame.frame.center.1 - middle.1) * frame.frame.face_scale,
    );
    let offset = rotated(shift, frame.frame.lean);
    holder.SetOffset(Vector3 {
        X: offset.0,
        Y: offset.1,
        Z: 0.0,
    })?;
    holder.SetScale(Vector3 {
        X: frame.frame.face_scale,
        Y: frame.frame.face_scale,
        Z: 1.0,
    })?;
    holder.SetOpacity(frame.frame.face_opacity)?;
    Ok(())
}

/// Cristal de la gota con su sombra, como en la librería.
fn fused_for(drop: &DropdownDropMenu) -> FusedGlass {
    FusedGlass {
        members: Vec::new(),
        outlines: vec![drop.frame.outline.clone()],
        look: Panel {
            bounds: drop.menu.panel.bounds,
            corner_radius: drop.menu.panel.corner_radius,
            border_width: 1.0,
            tint: drop.glass_tint,
            border: drop.glass_border,
        },
        source: GlassSource::Desktop,
    }
}

/// Un fotograma a medio camino entre el botón y el menú.
pub(crate) fn paint(
    compositor: &Compositor,
    painter: &Painter,
    parent: &ContainerVisual,
    frame: &DropdownDropMenu,
) -> Result<()> {
    // Abajo el botón que se desvanece.
    if 1.0 - frame.frame.glass_opacity > 0.0 {
        let button_holder = compositor.CreateContainerVisual()?;
        parent.Children()?.InsertAtTop(&button_holder)?;
        IconLayer::add(compositor, painter, &button_holder, &frame.button)?.update(
            compositor,
            painter,
            &frame.button,
        )?;
        button_holder.SetOpacity(1.0 - frame.frame.glass_opacity)?;
    }
    // Encima, el contorno de cristal con su sombra.
    {
        let glass_holder = compositor.CreateContainerVisual()?;
        parent.Children()?.InsertAtTop(&glass_holder)?;
        let fused = fused_for(frame);
        let _ = FluidLayer::add(compositor, &glass_holder, &fused, Some(frame.shadow))?;
        glass_holder.SetOpacity(frame.frame.glass_opacity)?;
    }
    if frame.frame.face_opacity > 0.0 {
        face_on_the_drop(compositor, painter, parent, frame, frame.trigger)?;
    }
    if frame.frame.content_opacity > 0.0 {
        content(compositor, painter, parent, &frame.menu, frame)?;
    }
    Ok(())
}

/// Pulsado, el menú crece un poco y cede hacia donde se arrastra.
pub(crate) fn flex(
    container: &ContainerVisual,
    trigger: dokka_scene::Rect,
    (scale, x, y): (f32, f32, f32),
) -> Result<()> {
    use windows_numerics::Vector2;
    let pivot = Vector2 {
        X: trigger.x + trigger.width / 2.0 + x,
        Y: trigger.y + trigger.height / 2.0 + y,
    };
    container.SetCenterPoint(Vector3 {
        X: pivot.X,
        Y: pivot.Y,
        Z: 0.0,
    })?;
    container.SetScale(Vector3 {
        X: scale,
        Y: scale,
        Z: 1.0,
    })
}
