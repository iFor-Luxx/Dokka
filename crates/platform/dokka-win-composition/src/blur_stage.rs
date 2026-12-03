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

use crate::blur_animation::LaunchpadBlurParams;
use crate::blur_effect::{BLUR_ANIMATABLE, SOURCE_NAME, create_blur_factory};
use crate::blur_transition::BlurTransition;

/// Por debajo de este radio se considera reposo y se oculta la copia.
const BLUR_ACTIVE_MIN: f32 = 0.01;

/// Superficie, pincel y copia del desenfoque, creados una sola vez.
#[derive(Clone)]
struct BlurTargets {
    surface: CompositionVisualSurface,
    brush: CompositionEffectBrush,
    sprite: SpriteVisual,
}

/// Versión desenfocada del contenido, creada de forma perezosa.
pub(crate) struct BlurStage {
    targets: Option<BlurTargets>,
    params: Option<LaunchpadBlurParams>,
    unsupported: bool,
    warned: bool,
    transition: BlurTransition,
}

impl BlurStage {
    pub(crate) fn new() -> Self {
        Self {
            targets: None,
            params: None,
            unsupported: false,
            warned: false,
            transition: BlurTransition::new(),
        }
    }

    /// Recibe las medidas del zoom (tema, vía shell y `SceneRenderer`).
    pub(crate) fn set_params(&mut self, params: Option<LaunchpadBlurParams>) {
        self.params = params;
    }

    /// Escribe el fallo del desenfoque una sola vez en consola.
    fn warn_once(&mut self, detail: &str) {
        Self::warn_flagged(&mut self.warned, detail);
    }

    /// Marca el aviso único; la transición avisa por aquí sin duplicar el texto.
    fn warn_flagged(warned: &mut bool, detail: &str) {
        if !*warned {
            *warned = true;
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
            self.transition
                .stop(self.targets.as_ref().map(|targets| &targets.brush));
            self.transition.note_rest(scene.blur);
            if let Some(targets) = &self.targets {
                targets.sprite.SetIsVisible(false)?;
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
            self.transition.note_fallback(scene.blur);
            return self.apply_classic(holder, content, scene, center);
        }
        if self.targets.is_none()
            && let Err(err) = self.ensure(compositor, root, content)
        {
            let detail = format!("al crear el efecto: {err}");
            self.warn_once(&detail);
            self.unsupported = true;
            self.transition.note_fallback(scene.blur);
            return self.apply_classic(holder, content, scene, center);
        }
        let targets = match self.targets.clone() {
            Some(targets) => targets,
            _ => {
                self.warn_once("efecto creado sin pincel ni copia");
                self.unsupported = true;
                self.transition.note_fallback(scene.blur);
                return self.apply_classic(holder, content, scene, center);
            }
        };
        if let Err(err) = self.apply_blurred(compositor, &targets, holder, content, scene, center) {
            let detail = format!("al aplicar el desenfoque: {err}");
            self.warn_once(&detail);
            self.transition.note_fallback(scene.blur);
            return self.apply_classic(holder, content, scene, center);
        }
        Ok(())
    }

    /// Copia desenfocada: el `holder` oculta el contenido nítido bajo la copia
    /// y la copia lleva el desvanecido y la escala. El radio lo anima el
    /// compositor una vez por transición; un giro relanza y un fallo fija.
    fn apply_blurred(
        &mut self,
        compositor: &Compositor,
        targets: &BlurTargets,
        holder: &ContainerVisual,
        content: &ContainerVisual,
        scene: &Scene,
        center: Vector3,
    ) -> Result<()> {
        let bounds = scene.panel.bounds;
        targets.surface.SetSourceSize(Vector2 {
            X: bounds.width,
            Y: bounds.height,
        })?;
        {
            let params = self.params;
            let (transition, warned) = (&mut self.transition, &mut self.warned);
            let mut warn = |detail: &str| Self::warn_flagged(&mut *warned, detail);
            transition.kick(
                compositor,
                &targets.brush,
                scene.blur,
                params.as_ref(),
                &mut warn,
            )?;
        }
        holder.SetOpacity(0.0)?;
        content.SetOpacity(1.0)?;
        content.SetScale(Vector3 {
            X: 1.0,
            Y: 1.0,
            Z: 1.0,
        })?;
        content.SetCenterPoint(center)?;
        targets.sprite.SetSize(Vector2 {
            X: bounds.width,
            Y: bounds.height,
        })?;
        targets.sprite.SetOffset(Vector3 {
            X: bounds.x,
            Y: bounds.y,
            Z: 0.0,
        })?;
        targets.sprite.SetCenterPoint(center)?;
        targets.sprite.SetScale(Vector3 {
            X: scene.scale,
            Y: scene.scale,
            Z: 1.0,
        })?;
        targets.sprite.SetOpacity(scene.opacity)?;
        targets.sprite.SetIsHitTestVisible(false)?;
        targets.sprite.SetIsVisible(true)
    }

    /// Zoom y desvanecido sin desenfoque, como antes del efecto.
    fn apply_classic(
        &self,
        holder: &ContainerVisual,
        content: &ContainerVisual,
        scene: &Scene,
        center: Vector3,
    ) -> Result<()> {
        if let Some(targets) = &self.targets {
            targets.sprite.SetIsVisible(false)?;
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
        self.targets = Some(BlurTargets {
            surface,
            brush,
            sprite,
        });
        Ok(())
    }
}
