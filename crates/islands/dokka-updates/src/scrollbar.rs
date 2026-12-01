//! Barra de desplazamiento propia de las novedades, estilo macOS: una barrita
//! fina y redonda que aparece al desplazar o al acercar el cursor, se ensancha
//! al tocarla, se puede arrastrar y se desvanece sola.

use dokka_scene::{Color, Panel, Rect};
use dokka_theme::{Theme, updates as measures};

use super::state::{UpdateControl, UpdateWindow};

/// Estado de la barrita: cuánto se ve y por qué se queda visible.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ScrollBar {
    /// De 0 (invisible) a 1 (plena).
    visibility: f32,
    /// Segundos desde el último movimiento.
    idle: f32,
    over_card: bool,
    /// Distancia del clic al borde superior de la barrita mientras se arrastra.
    drag: Option<f32>,
}

impl ScrollBar {
    pub(crate) fn new() -> Self {
        Self {
            visibility: 0.0,
            idle: measures::SCROLL_HOLD_SECONDS,
            over_card: false,
            drag: None,
        }
    }

    /// Muestra la barrita y reinicia la espera para desvanecerse.
    pub(crate) fn touch(&mut self) {
        self.idle = 0.0;
    }

    pub(crate) fn set_over_card(&mut self, over: bool) {
        self.over_card = over;
        if over {
            self.idle = 0.0;
        }
    }

    pub(crate) fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    pub(crate) fn end_drag(&mut self) {
        self.drag = None;
    }

    /// Se queda visible mientras el cursor está en la tarjeta o la arrastra.
    fn held(&self) -> bool {
        self.over_card || self.drag.is_some()
    }

    fn target(&self) -> f32 {
        if self.held() || self.idle < measures::SCROLL_HOLD_SECONDS {
            1.0
        } else {
            0.0
        }
    }

    /// Avanza la espera y el desvanecido; `true` si aún hay movimiento.
    pub(crate) fn advance(&mut self, seconds: f32) -> bool {
        if self.held() {
            self.idle = 0.0;
        } else {
            self.idle += seconds;
        }
        let target = self.target();
        let speed = if target > self.visibility {
            measures::SCROLL_FADE_IN_SPEED
        } else {
            measures::SCROLL_FADE_OUT_SPEED
        };
        let step = speed * seconds;
        if self.visibility < target {
            self.visibility = (self.visibility + step).min(target);
        } else {
            self.visibility = (self.visibility - step).max(target);
        }
        self.is_animating()
    }

    pub(crate) fn is_animating(&self) -> bool {
        (self.visibility - self.target()).abs() > 0.001 || (self.visibility > 0.0 && !self.held())
    }

    /// Transparencia en pasos enteros, para repintar pocas veces.
    pub(crate) fn alpha_step(&self) -> u8 {
        (self.visibility * measures::SCROLL_FADE_STEPS).round() as u8
    }
}

impl UpdateWindow {
    /// Cuánto se puede desplazar con el alto que se dibuja ahora.
    fn scroll_range(&self) -> f32 {
        (self.notes_content() - measures::notes_visible_height(self.layout_height())).max(0.0)
    }

    /// Barrita en coordenadas de contenido; `None` si todo cabe.
    pub(crate) fn thumb_rect(&self) -> Option<Rect> {
        let range = self.scroll_range();
        if range <= 0.5 {
            return None;
        }
        let total = self.notes_content();
        let visible = total - range;
        let (track_top, track_height) = self.track();
        let height =
            (track_height * visible / total).clamp(measures::SCROLL_THUMB_MIN, track_height);
        let fraction = (self.scroll_offset() / range).clamp(0.0, 1.0);
        let width = if self.thumb_is_wide() {
            measures::SCROLL_THUMB_WIDTH_WIDE
        } else {
            measures::SCROLL_THUMB_WIDTH
        };
        Some(Rect {
            x: measures::CARD_LEFT + measures::card_width() - measures::SCROLL_THUMB_EDGE - width,
            y: track_top + (track_height - height) * fraction,
            width,
            height,
        })
    }

    /// Principio y largo del recorrido de la barrita.
    fn track(&self) -> (f32, f32) {
        let top = measures::CARD_TOP + measures::SCROLL_THUMB_INSET;
        let height =
            measures::card_height(self.layout_height()) - measures::SCROLL_THUMB_INSET * 2.0;
        (top, height.max(1.0))
    }

    pub(crate) fn thumb_is_wide(&self) -> bool {
        self.bar.is_dragging() || self.hovered() == Some(UpdateControl::ScrollThumb)
    }

    /// `true` si el punto está en la barrita, con un poco de aire para tocarla.
    pub(crate) fn thumb_hit(&self, x: f32, y: f32) -> bool {
        let Some(thumb) = self.thumb_rect() else {
            return false;
        };
        let slop = 4.0;
        x >= thumb.x - slop
            && x <= thumb.x + thumb.width + slop
            && y >= thumb.y
            && y <= thumb.y + thumb.height
    }

    /// `true` si el punto cae en la tarjeta de novedades.
    pub(crate) fn in_card(&self, x: f32, y: f32) -> bool {
        x >= measures::CARD_LEFT
            && x <= measures::CARD_LEFT + measures::card_width()
            && y >= measures::CARD_TOP
            && y <= measures::CARD_TOP + measures::card_height(self.layout_height())
    }

    /// Empieza a arrastrar la barrita desde `y`.
    pub(crate) fn begin_thumb_drag(&mut self, y: f32) {
        if let Some(thumb) = self.thumb_rect() {
            self.bar.drag = Some(y - thumb.y);
            self.bar.touch();
        }
    }

    /// Lleva las novedades adonde pide la barrita arrastrada hasta `y`.
    pub(crate) fn drag_thumb(&mut self, y: f32) {
        let (Some(grab), Some(thumb)) = (self.bar.drag, self.thumb_rect()) else {
            return;
        };
        let (track_top, track_height) = self.track();
        let travel = (track_height - thumb.height).max(1.0);
        let fraction = ((y - grab - track_top) / travel).clamp(0.0, 1.0);
        let wanted = fraction * self.scroll_range();
        let delta = wanted - self.scroll_offset();
        self.scroll(delta);
    }

    /// Panel de la barrita para la escena; sin desbordar mide cero.
    pub(crate) fn scrollbar_panel(&self, theme: &Theme) -> Panel {
        let base = if self.thumb_is_wide() {
            theme.updates.scroll_thumb_active
        } else {
            theme.updates.scroll_thumb
        };
        let fade = f32::from(self.bar.alpha_step()) / measures::SCROLL_FADE_STEPS;
        let tint = Color {
            alpha: (f32::from(base.alpha) * fade).round() as u8,
            ..base
        };
        let bounds = self.thumb_rect().unwrap_or(Rect {
            x: 0.0,
            y: 0.0,
            width: 0.0,
            height: 0.0,
        });
        Panel {
            bounds,
            corner_radius: bounds.width / 2.0,
            border_width: 0.0,
            tint,
            border: tint,
        }
    }

    /// Fuerza del desenfoque de arriba y de abajo según lo desplazado.
    pub(crate) fn veil_strengths(&self) -> (f32, f32) {
        let range = self.scroll_range();
        let scroll = self.scroll_offset();
        let top =
            (scroll / measures::VEIL_FULL_SCROLL).clamp(0.0, 1.0) * measures::VEIL_MAX_STRENGTH;
        let bottom = ((range - scroll) / measures::VEIL_FULL_SCROLL).clamp(0.0, 1.0)
            * measures::VEIL_MAX_STRENGTH;
        (top, bottom)
    }
}
