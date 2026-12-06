//! Desenfoque progresivo reutilizable (`dokka_scene::GradualBlur`).
//!
//! Capas de desenfoque sobre el fondo de la propia ventana, ancladas al
//! borde, cada vez más cortas y más fuertes: el radio crece de forma
//! exponencial, así el paso de la capa más alta apenas se ve. Encima va un
//! lavado del color de fondo en curva suave, que esconde los pasos fuertes.
//! La idea (capas y curva) sigue a `GradualBlur` de React Bits; el código es
//! propio. Si el desenfoque no se puede crear, queda solo el lavado.

use std::cell::Cell;

use dokka_scene::{BlurEdge, GradualBlur};
use windows::UI::Composition::{
    CompositionEffectBrush, CompositionMappingMode, Compositor, ContainerVisual, SpriteVisual,
};
use windows::core::{Error, HSTRING, Interface, Result};
use windows_numerics::{Vector2, Vector3};

use crate::gradual_blur_effect::{BACKDROP_NAME, GRADUAL_ANIMATABLE, create_gradual_blur_factory};
use crate::windows_color::windows_color;

/// Por debajo de esta intensidad no se dibuja.
const ACTIVE_MIN: f32 = 0.01;
/// Paradas del lavado: suficientes para que la curva no marque bandas.
const WASH_STOPS: u8 = 8;

/// Visuales de un desenfoque progresivo.
pub(crate) struct GradualBlurLayer {
    /// De la más alta (abajo en el orden) a la más corta (arriba).
    blurs: Vec<SpriteVisual>,
    wash: SpriteVisual,
    /// Último radio aplicado a las capas, para ajustar en sitio si cambia.
    radius: Cell<f32>,
    /// Capas pedidas al crear (`layers.max(1)`); el pincel se lee del sprite.
    count: u8,
}

impl GradualBlurLayer {
    /// Cuelga el desenfoque y su lavado de `parent`. Devuelve además el
    /// error del desenfoque, si lo hubo, para avisar sin perder el lavado.
    pub(crate) fn create(
        compositor: &Compositor,
        parent: &ContainerVisual,
        data: &GradualBlur,
    ) -> Result<(Self, Option<Error>)> {
        let count = data.layers.max(1);
        let (blurs, failure) = match blur_stack(compositor, parent, data) {
            Ok(blurs) => (blurs, None),
            Err(error) => (Vec::new(), Some(error)),
        };
        let wash = wash_sprite(compositor, data)?;
        parent.Children()?.InsertAtTop(&wash)?;
        Ok((
            Self {
                blurs,
                wash,
                radius: Cell::new(data.blur_radius),
                count,
            },
            failure,
        ))
    }

    /// Mueve, redimensiona y ajusta la intensidad y el radio.
    pub(crate) fn update(&self, data: &GradualBlur) -> Result<()> {
        let bounds = data.bounds;
        let width = bounds.width.max(0.0);
        let height = bounds.height.max(0.0);
        let visible = data.strength > ACTIVE_MIN && width > 0.0 && height > 0.0;
        // El radio se ajusta en sitio sobre el pincel de cada capa, sin
        // reconstruir; si no cambió no se escribe nada. Se lee desde el
        // sprite con `cast` para no guardar otro dueño del pincel.
        if data.blur_radius != self.radius.get() {
            for (index, sprite) in self.blurs.iter().enumerate() {
                let brush: CompositionEffectBrush = sprite.Brush()?.cast()?;
                brush.Properties()?.InsertScalar(
                    &HSTRING::from(GRADUAL_ANIMATABLE),
                    layer_radius(data.blur_radius, index as u8, self.count),
                )?;
            }
            self.radius.set(data.blur_radius);
        }
        let count = self.blurs.len();
        for (index, sprite) in self.blurs.iter().enumerate() {
            let part = height * (count - index) as f32 / count as f32;
            let top = match data.edge {
                BlurEdge::Top => bounds.y,
                BlurEdge::Bottom => bounds.y + height - part,
            };
            place(sprite, bounds.x, top, width, part)?;
            sprite.SetOpacity(data.strength)?;
            sprite.SetIsVisible(visible)?;
        }
        place(&self.wash, bounds.x, bounds.y, width, height)?;
        self.wash.SetOpacity(data.strength)?;
        self.wash.SetIsVisible(visible)
    }
}

fn place(sprite: &SpriteVisual, x: f32, y: f32, width: f32, height: f32) -> Result<()> {
    sprite.SetOffset(Vector3 { X: x, Y: y, Z: 0.0 })?;
    sprite.SetSize(Vector2 {
        X: width,
        Y: height,
    })
}

/// Desenfoque acumulado a una fracción `t` del camino hacia el borde.
fn level(max: f32, t: f32) -> f32 {
    max * ((4.0 * t).exp2() - 1.0) / 15.0
}

/// Radio de una capa: lo que falta para llegar a su nivel (los gaussianos
/// se suman en cuadratura). Se usa al crear y al actualizar.
fn layer_radius(max: f32, index: u8, count: u8) -> f32 {
    let from = level(max, f32::from(index) / f32::from(count));
    let to = level(max, f32::from(index + 1) / f32::from(count));
    (to * to - from * from).max(0.0).sqrt()
}

/// Crea las capas; el radio de cada una es lo que falta para llegar a su
/// nivel (los gaussianos se suman en cuadratura).
fn blur_stack(
    compositor: &Compositor,
    parent: &ContainerVisual,
    data: &GradualBlur,
) -> Result<Vec<SpriteVisual>> {
    let factory = create_gradual_blur_factory(compositor)?;
    let count = data.layers.max(1);
    let mut sprites = Vec::with_capacity(usize::from(count));
    for index in 0..count {
        let radius = layer_radius(data.blur_radius, index, count);
        let brush = factory.CreateBrush()?;
        brush.SetSourceParameter(
            &HSTRING::from(BACKDROP_NAME),
            &compositor.CreateBackdropBrush()?,
        )?;
        brush
            .Properties()?
            .InsertScalar(&HSTRING::from(GRADUAL_ANIMATABLE), radius)?;
        let sprite = compositor.CreateSpriteVisual()?;
        sprite.SetBrush(&brush)?;
        sprite.SetIsHitTestVisible(false)?;
        sprite.SetIsVisible(false)?;
        parent.Children()?.InsertAtTop(&sprite)?;
        sprites.push(sprite);
    }
    Ok(sprites)
}

/// Lavado del color de fondo: transparente en el lado interior y con todo su
/// alfa en el borde, en curva suave. En relativo, sigue al tamaño solo.
fn wash_sprite(compositor: &Compositor, data: &GradualBlur) -> Result<SpriteVisual> {
    let base = windows_color(data.tint);
    let brush = compositor.CreateLinearGradientBrush()?;
    brush.SetMappingMode(CompositionMappingMode::Relative)?;
    let (edge, inner) = match data.edge {
        BlurEdge::Top => (0.0, 1.0),
        BlurEdge::Bottom => (1.0, 0.0),
    };
    brush.SetStartPoint(Vector2 { X: 0.5, Y: inner })?;
    brush.SetEndPoint(Vector2 { X: 0.5, Y: edge })?;
    let stops = brush.ColorStops()?;
    for step in 0..=WASH_STOPS {
        let t = f32::from(step) / f32::from(WASH_STOPS);
        let smooth = t * t * t * (t * (t * 6.0 - 15.0) + 10.0);
        let mut color = base;
        color.A = (f32::from(base.A) * smooth).round() as u8;
        stops.Append(&compositor.CreateColorGradientStopWithOffsetAndColor(t, color)?)?;
    }
    let sprite = compositor.CreateSpriteVisual()?;
    sprite.SetBrush(&brush)?;
    sprite.SetIsHitTestVisible(false)?;
    sprite.SetIsVisible(false)?;
    Ok(sprite)
}
