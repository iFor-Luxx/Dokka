//! Lo que muestra el Centro de control, sin saber de dónde sale.

use std::sync::Arc;

use dokka_model::{
    ControlArrangement, NetworkState, NowPlayingInfo, SystemToggleStates, VolumeState,
};
use dokka_scene::Bitmap;

use super::motion::ControlRects;

use super::drag::ControlDrag;

/// Estado que pinta el panel: red, volumen, reproducción en curso, carátula,
/// brillo y orden, tamaños y ocultos de los controles.
#[derive(Debug, Clone, PartialEq)]
pub struct ControlCenterProps {
    pub network: NetworkState,
    pub volume: VolumeState,
    pub now_playing: NowPlayingInfo,
    /// Carátula real; sin ella la tarjeta muestra su marcador.
    pub artwork: Option<Arc<Bitmap>>,
    /// Brillo del monitor de 0 a 1; `None` sin DDC: sin tarjeta.
    pub brightness: Option<f32>,
    /// Orden, tamaños y ocultos; no se dibuja lo oculto ni responde.
    pub arrangement: ControlArrangement,
    /// Último estado conocido de cada interruptor (`None` = no disponible
    /// en este equipo). Todo `None` por defecto.
    pub toggles: SystemToggleStates,
    /// Pieza en vuelo con su cursor relativo al panel; `None` sin arrastre.
    pub drag: Option<ControlDrag>,
    /// Dónde está dibujada cada pieza ahora, si se están moviendo; `None`
    /// las dibuja en su sitio final.
    pub motion: Option<ControlRects>,
}

/// Zona pulsable del panel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ControlCenterHit {
    Network,
    /// Interruptor del sistema pulsado (ponerlo en este valor lo decide la isla).
    Toggle(dokka_model::SystemToggle),
    /// Punto del deslizador de volumen, de 0 (mínimo) a 1 (máximo).
    Slider(f32),
    /// Punto del deslizador de brillo, de 0 (mínimo) a 1 (máximo).
    Brightness(f32),
    Mute,
    Previous,
    /// Pausa o reanuda la música (botón central de su tarjeta).
    MusicToggle,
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
}
