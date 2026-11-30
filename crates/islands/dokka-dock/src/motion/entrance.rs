//! Entrada al arrancar: el dock aparece en su sitio como una pieza corta
//! que se extiende a lo largo, y cada icono crece desde su centro.
//!
//! Solo corre una vez al arrancar; al terminar queda marcada y nunca vuelve
//! (ni con Launchpad, Preferencias, apps nuevas o el auto-ocultado). El final
//! total no depende del número de iconos: la separación ya reparte un margen
//! fijo, así que el tope vale para cualquier cantidad.

use dokka_animation::ease_out_back;
use dokka_theme::entrance as measures;

/// Fin de la entrada valga lo que valga el número de iconos.
const TOTAL_SECONDS: f32 = measures::ICON_FIRST_DELAY_SECONDS
    + measures::ICON_STAGGER_BUDGET_SECONDS
    + measures::ICON_DURATION_SECONDS;

/// Entrada del dock, contada desde el arranque.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Entrance {
    elapsed: f32,
    done: bool,
}

impl Entrance {
    pub(crate) fn new() -> Self {
        Self {
            elapsed: 0.0,
            done: false,
        }
    }

    /// Separación entre iconos según cuántos haya.
    pub(crate) fn stagger(count: usize) -> f32 {
        if count <= 1 {
            return 0.0;
        }
        (measures::ICON_STAGGER_BUDGET_SECONDS / (count - 1) as f32)
            .min(measures::ICON_MAX_STAGGER_SECONDS)
    }

    /// Avanza el tiempo; indica si la entrada sigue en curso.
    pub(crate) fn advance(&mut self, seconds: f32) -> bool {
        if !self.done {
            self.elapsed += seconds.max(0.0);
            if self.elapsed >= TOTAL_SECONDS {
                self.done = true;
            }
        }
        self.is_animating()
    }

    /// `true` mientras la entrada corre (solo la primera vez).
    pub(crate) fn is_animating(&self) -> bool {
        !self.done && self.elapsed < TOTAL_SECONDS
    }

    /// `true` cuando el fondo ya debe verse (pieza corta al principio).
    pub(crate) fn panel_visible(&self) -> bool {
        self.elapsed >= measures::DOCK_DELAY_SECONDS
    }

    /// Crecimiento del fondo de 0 (corto) a 1 (largo normal), con rebote leve.
    pub(crate) fn panel_eased(&self) -> f32 {
        if measures::DOCK_DURATION_SECONDS <= 0.0 {
            return 1.0;
        }
        let progress =
            (self.elapsed - measures::DOCK_DELAY_SECONDS) / measures::DOCK_DURATION_SECONDS;
        ease_out_back(progress.clamp(0.0, 1.0))
    }

    /// Escala de un icono (0 al empezar, 1 en reposo con rebote leve).
    pub(crate) fn icon_scale(&self, index: usize, count: usize) -> f32 {
        if measures::ICON_DURATION_SECONDS <= 0.0 {
            return 1.0;
        }
        let delay = measures::ICON_FIRST_DELAY_SECONDS + index as f32 * Self::stagger(count);
        let progress = (self.elapsed - delay) / measures::ICON_DURATION_SECONDS;
        ease_out_back(progress.clamp(0.0, 1.0)).max(0.0)
    }
}
