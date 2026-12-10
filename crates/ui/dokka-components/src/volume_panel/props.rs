use std::sync::Arc;

use crate::slider::Swell;
use crate::switch::Lens;
use dokka_scene::Bitmap;

/// Lo que se tocó del panel de volumen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum VolumePanelHit {
    /// La barra, con el valor elegido de 0 a 1.
    Slider(f32),
    /// Una salida de la lista, por su índice visible.
    Output(usize),
    /// El botón de silencio.
    Mute,
    /// La fila que abre los ajustes.
    Settings,
    /// La fila "Opciones avanzadas", que muestra u oculta las apps.
    Advanced,
    /// El icono de una app: silencia solo esa.
    AppMute(usize),
    /// La barra de una app, con el valor elegido de 0 a 1.
    AppSlider(usize, f32),
    /// El botón del menú de salidas de una app.
    AppOutputs(usize),
}

/// El volumen de una app dentro del mezclador.
#[derive(Debug, Clone, PartialEq)]
pub struct AppVolume {
    /// Nombre de la app.
    pub name: String,
    /// Su icono, si ya se tiene.
    pub icon: Option<Arc<Bitmap>>,
    /// De 0 (silencio) a 1 (máximo).
    pub level: f32,
    /// Silenciada solo ella.
    pub is_muted: bool,
    /// Por qué salida suena, por su índice; `None` sigue a la predeterminada.
    pub output: Option<usize>,
}

/// Las "Opciones avanzadas": el volumen y la salida de cada app.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumeMixer<'a> {
    /// Las apps que están sonando.
    pub apps: &'a [AppVolume],
    /// Cuánto está desplegado el apartado, de 0 a 1.
    pub open: f32,
    /// La app cuya barra se mantiene pulsada, para abrir su tirador en lente.
    pub held: Option<usize>,
}

/// Lo que necesita el panel, sin saber de dónde sale el volumen.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VolumePanelProps<'a> {
    /// De 0 (silencio) a 1 (máximo).
    pub level: f32,
    /// Todo el equipo silenciado.
    pub is_muted: bool,
    /// Zona bajo el cursor, si hay alguna.
    pub hovered: Option<VolumePanelHit>,
    /// Cuánto está abierto en lente el tirador.
    pub swell: Swell,
    /// El interruptor de silencio; créalo con `Lens::at(is_muted)`.
    pub mute_switch: Lens,
    /// El mezclador por app; `None` deja el panel sencillo.
    pub mixer: Option<VolumeMixer<'a>>,
}
