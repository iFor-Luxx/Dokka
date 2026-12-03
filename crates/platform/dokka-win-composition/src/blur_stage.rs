//! Copia desenfocada del contenido durante el zoom del Launchpad.
//!
//! Captura el `content` con un `CompositionVisualSurface` y lo pinta con un
//! pincel gaussiano sobre un `SpriteVisual` hermano. Con desenfoque activo el
//! `holder` se oculta y solo se ve la copia; en reposo se muestra el contenido
//! directo, sin efectos. El pincel se crea una sola vez y se reutiliza; si
//! falla, se sigue con el zoom clásico y el fallo se escribe una vez. El radio
//! lo anima el compositor una vez por transición (`blur_animation`, misma curva
//! y duración que el zoom, con las medidas que entrega el shell desde el tema)
//! y no se toca mientras corre. Sin medidas se aplica el zoom clásico, sin
//! crear el efecto. Un giro relanza desde el valor actual; si lanzarla falla,
//! se fija el valor pedido ese fotograma.

use dokka_scene::Scene;
use windows::UI::Composition::{
    CompositionEffectBrush, CompositionVisualSurface, Compositor, ContainerVisual, SpriteVisual,
};
use windows::core::{HSTRING, Result};
use windows_numerics::{Vector2, Vector3};

use crate::blur_animation::{LaunchpadBlurParams, start_blur_animation};
use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_blur_factory};

/// Por debajo de este radio se considera reposo y se oculta la copia.
const BLUR_ACTIVE_MIN: f32 = 0.01;
/// Para decidir la dirección: por encima se considera giro, no ruido.
const DIRECTION_EPS: f32 = 0.001;

/// Versión desenfocada del contenido, creada de forma perezosa.
pub(crate) struct BlurStage {
    brush: Option<CompositionEffectBrush>,
    surface: Option<CompositionVisualSurface>,
    sprite: Option<SpriteVisual>,
    params: Option<LaunchpadBlurParams>,
    unsupported: bool,
    warned: bool,
    animating: bool,
    anim_opening: bool,
    last_blur: f32,
    last_active: bool,
}

impl BlurStage {
    pub(crate) fn new() -> Self {
        Self {
            brush: None,
            surface: None,
            sprite: None,
            params: None,
            unsupported: false,
            warned: false,
            animating: false,
            anim_opening: true,
            last_blur: 0.0,
            last_active: false,
        }
    }

    /// Recibe las medidas del zoom (tema, vía shell y `SceneRenderer`).
    pub(crate) fn set_params(&mut self, params: Option<LaunchpadBlurParams>) {
        self.params = params;
    }

    /// Escribe el fallo del desenfoque una sola vez en consola.
    fn warn_once(&mut self, detail: &str) {
        if !self.warned {
            self.warned = true;
            eprintln!("[dokka-win-composition] desenfoque desactivado ({detail})");
        }
    }

    /// Aplica opacidad, escala y desenfoque. En reposo muestra el `holder` y deja
    /// el contenido normal con la copia oculta; en transición oculta el
    /// `holder`, deja el contenido como fuente limpia (opaco y sin escalar) y
    /// la copia visible lleva el desvanecido y la escala de la escena.
    pub(crate) fn apply(
        &mut self,
        compositor: &Compositor,
        root: &ContainerVisual,
        backdrop: &ContainerVisual,
        holder: &ContainerVisual,
        content: &ContainerVisual,
        scene: &Scene,
    ) -> Result<()> {
        let bounds = scene.panel.bounds;
        let center = Vector3 {
            X: bounds.x + bounds.width / 2.0,
            Y: bounds.y + bounds.height / 2.0,
            Z: 0.0,
        };
        backdrop.SetOpacity(scene.opacity)?;
        if scene.blur <= BLUR_ACTIVE_MIN {
            self.stop_blur_animation();
            self.last_blur = scene.blur;
            self.last_active = false;
            if let Some(sprite) = &self.sprite {
                sprite.SetIsVisible(false)?;
            }
            holder.SetOpacity(1.0)?;
            content.SetOpacity(scene.opacity)?;
            content.SetScale(Vector3 {
                X: scene.scale,
                Y: scene.scale,
                Z: 1.0,
            })?;
            return content.SetCenterPoint(center);
        }
        // Sin medidas del tema no hay efecto: camino clásico, sin crearlo.
        if self.params.is_none() || self.unsupported {
            self.animating = false;
            self.last_blur = scene.blur;
            self.last_active = true;
            return self.apply_classic(holder, content, scene, center);
        }
        if self.brush.is_none()
            && let Err(err) = self.ensure(compositor, root, content)
        {
            let detail = format!("al crear el efecto: {err}");
            self.warn_once(&detail);
            self.unsupported = true;
            self.animating = false;
            self.last_blur = scene.blur;
            self.last_active = true;
            return self.apply_classic(holder, content, scene, center);
        }
        let (surface, brush, sprite) = match (
            self.surface.clone(),
            self.brush.clone(),
            self.sprite.clone(),
        ) {
            (Some(surface), Some(brush), Some(sprite)) => (surface, brush, sprite),
            _ => {
                self.warn_once("efecto creado sin pincel ni copia");
                self.unsupported = true;
                self.animating = false;
                self.last_blur = scene.blur;
                self.last_active = true;
                return self.apply_classic(holder, content, scene, center);
            }
        };
        if let Err(err) = self.apply_blurred(
            compositor, &surface, &brush, &sprite, holder, content, scene, center,
        ) {
            let detail = format!("al aplicar el desenfoque: {err}");
            self.warn_once(&detail);
            self.animating = false;
            self.last_blur = scene.blur;
            self.last_active = true;
            return self.apply_classic(holder, content, scene, center);
        }
        Ok(())
    }

    /// Detiene el radio animado sin tocar el valor base: la copia queda oculta.
    fn stop_blur_animation(&mut self) {
        if !self.animating {
            return;
        }
        if let Some(brush) = &self.brush {
            let _ = brush.StopAnimation(&HSTRING::from(BLUR_ANIMATABLE));
        }
        self.animating = false;
    }

    /// Copia desenfocada: el `holder` oculta el contenido nítido bajo la copia
    /// y la copia lleva el desvanecido y la escala. El radio lo anima el
    /// compositor una vez por transición; un giro relanza y un fallo fija.
    fn apply_blurred(
        &mut self,
        compositor: &Compositor,
        surface: &CompositionVisualSurface,
        brush: &CompositionEffectBrush,
        sprite: &SpriteVisual,
        holder: &ContainerVisual,
        content: &ContainerVisual,
        scene: &Scene,
        center: Vector3,
    ) -> Result<()> {
        let bounds = scene.panel.bounds;
        surface.SetSourceSize(Vector2 {
            X: bounds.width,
            Y: bounds.height,
        })?;
        self.kick_blur_animation(compositor, brush, scene.blur)?;
        holder.SetOpacity(0.0)?;
        content.SetOpacity(1.0)?;
        content.SetScale(Vector3 {
            X: 1.0,
            Y: 1.0,
            Z: 1.0,
        })?;
        content.SetCenterPoint(center)?;
        sprite.SetSize(Vector2 {
            X: bounds.width,
            Y: bounds.height,
        })?;
        sprite.SetOffset(Vector3 {
            X: bounds.x,
            Y: bounds.y,
            Z: 0.0,
        })?;
        sprite.SetCenterPoint(center)?;
        sprite.SetScale(Vector3 {
            X: scene.scale,
            Y: scene.scale,
            Z: 1.0,
        })?;
        sprite.SetOpacity(scene.opacity)?;
        sprite.SetIsHitTestVisible(false)?;
        sprite.SetIsVisible(true)
    }

    /// Lanza el radio una vez por transición y no lo toca mientras corre. Al
    /// arrancar desde reposo, lejos (cerca del máximo) es apertura y cerca es
    /// cierre; en transición, el giro se ve en la tendencia pedida.
    fn kick_blur_animation(
        &mut self,
        compositor: &Compositor,
        brush: &CompositionEffectBrush,
        blur: f32,
    ) -> Result<()> {
        let Some(params) = self.params else {
            return Ok(());
        };
        let opening = if !self.last_active {
            blur >= params.blur_max * 0.5
        } else if (blur - self.last_blur).abs() <= DIRECTION_EPS {
            self.anim_opening
        } else {
            blur < self.last_blur
        };
        self.last_blur = blur;
        self.last_active = true;
        if self.animating && opening == self.anim_opening {
            return Ok(());
        }
        match start_blur_animation(compositor, brush, blur, opening, &params) {
            Ok(()) => {
                self.animating = true;
                self.anim_opening = opening;
                Ok(())
            }
            Err(err) => {
                let detail = format!("al animar el desenfoque: {err}");
                self.warn_once(&detail);
                self.animating = false;
                self.anim_opening = opening;
                brush
                    .Properties()?
                    .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), blur)?;
                Ok(())
            }
        }
    }

    /// Zoom y desvanecido sin desenfoque, como antes del efecto.
    fn apply_classic(
        &self,
        holder: &ContainerVisual,
        content: &ContainerVisual,
        scene: &Scene,
        center: Vector3,
    ) -> Result<()> {
        if let Some(sprite) = &self.sprite {
            sprite.SetIsVisible(false)?;
        }
        holder.SetOpacity(1.0)?;
        content.SetOpacity(scene.opacity)?;
        content.SetScale(Vector3 {
            X: scene.scale,
            Y: scene.scale,
            Z: 1.0,
        })?;
        content.SetCenterPoint(center)
    }

    /// Crea superficie, pinceles y copia una sola vez.
    fn ensure(
        &mut self,
        compositor: &Compositor,
        root: &ContainerVisual,
        content: &ContainerVisual,
    ) -> Result<()> {
        let surface = compositor.CreateVisualSurface()?;
        surface.SetSourceVisual(content)?;
        let surface_brush = compositor.CreateSurfaceBrushWithSurface(&surface)?;
        let factory = create_blur_factory(compositor)?;
        let brush = factory.CreateBrush()?;
        brush.SetSourceParameter(&HSTRING::from(SOURCE_NAME), &surface_brush)?;
        brush
            .Properties()?
            .InsertScalar(&HSTRING::from(BLUR_ANIMATABLE), BLUR_ACTIVE_MIN)?;
        let sprite = compositor.CreateSpriteVisual()?;
        sprite.SetBrush(&brush)?;
        sprite.SetIsHitTestVisible(false)?;
        sprite.SetIsVisible(false)?;
        root.Children()?.InsertAtTop(&sprite)?;
        self.surface = Some(surface);
        self.brush = Some(brush);
        self.sprite = Some(sprite);
        Ok(())
    }
}
