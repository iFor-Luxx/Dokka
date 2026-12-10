//! Lo que muestra el Centro de control, sin saber de dónde sale.

use std::sync::Arc;

use dokka_model::{
    ControlCells, ControlItem, HiddenControls, NetworkState, NowPlayingInfo, VolumeState,
};
use dokka_scene::{Bitmap, Rect};

use crate::slider::Swell;

/// Estado que pinta el panel: red, volumen, reproducción en curso, carátula,
/// brillo y qué controles están ocultos.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlCenterProps {
    pub network: NetworkState,
    pub volume: VolumeState,
    pub now_playing: NowPlayingInfo,
    /// Carátula real; sin ella la tarjeta muestra su marcador.
    pub artwork: Option<Arc<Bitmap>>,
    /// Brillo del monitor de 0 a 1; `None` sin DDC: sin tarjeta.
    pub brightness: Option<f32>,
    /// Controles ocultos; no se dibujan ni responden.
    pub hidden: HiddenControls,
    /// Casilla propia de cada pieza; la rejilla colapsa las filas vacías.
    pub cells: ControlCells,
    /// Posición animada de cada pieza en coordenadas locales del panel;
    /// `None` usa su destino (reposo). Lo rellena la isla por fotograma.
    pub motion: ControlMotionRects,
    /// Pieza levantada y cuánto (de 0 a 1); `None` sin arrastre.
    pub lifted: Option<(ControlItem, f32)>,
    /// Pieza agarrada que deja su hueco punteado; `None` sin arrastre.
    pub ghost: Option<ControlItem>,
    /// Gota de cada pieza con fusión (todo menos deslizadores); vacío sin gotas.
    pub liquid: Vec<(ControlItem, dokka_liquid_glass::LiquidMotion)>,
    /// Lente del tirador de Sonido.
    pub volume_swell: Swell,
    /// Lente del tirador de Pantalla.
    pub brightness_swell: Swell,
}

/// Posición animada de cada pieza en coordenadas locales del panel
/// (origen en su esquina). `None` es su destino sin animar.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ControlMotionRects {
    rects: [Option<Rect>; 13],
}

impl ControlMotionRects {
    /// Rectángulos locales ya calculados, uno por pieza de fábrica.
    pub fn new(rects: [Option<Rect>; 13]) -> Self {
        Self { rects }
    }

    /// Rectángulo local de esta pieza, si se está animando.
    pub fn get(self, item: ControlItem) -> Option<Rect> {
        self.rects[item as usize]
    }

    /// Fija el rectángulo local de esta pieza (`None` vuelve a su destino).
    pub fn set(&mut self, item: ControlItem, rect: Option<Rect>) {
        self.rects[item as usize] = rect;
    }
}

/// Zona pulsable del panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControlCenterHit {
    Network,
    /// Punto del deslizador de volumen, de 0 (mínimo) a 1 (máximo).
    Slider(f32),
    /// Punto del deslizador de brillo, de 0 (mínimo) a 1 (máximo).
    Brightness(f32),
    Mute,
    Previous,
    Toggle,
    Next,
    Preferences,
    Desktop,
    Lock,
    TaskView,
    Project,
    Calculator,
    ScreenClip,
    Clock,
    TaskManager,
    /// Burbuja "Editar controles" bajo la rejilla (solo sin editar).
    Edit,
    /// Botón "−" de este control (solo al editar): se oculta al momento.
    Remove(dokka_model::ControlItem),
    /// Pieza visible para arrastrar en modo editar (no su "−").
    Grab(dokka_model::ControlItem),
}
