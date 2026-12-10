//! Datos puros del menú compacto a medio abrir: la gota y lo que va encima.
//!
//! Copia los campos de `DropFrame` de la librería (`components/dropdown_menu`
//! y `demos/dropdown_menu`) más el botón redondo, lo que lleva el botón, el
//! menú ya medido (sin su fondo, que lo pone la gota) y su sombra. La isla
//! los calcula con `DropdownDrop::frame`; el pintor los dibuja sin lógica.

use crate::{Color, Icon, Overlay, Rect, Shadow};

/// Un fotograma de la gota entre el botón y el menú, con sus opacidades.
#[derive(Debug, Clone, PartialEq)]
pub struct DropdownDropFrame {
    /// Contorno cerrado de la gota de cristal.
    pub outline: Vec<(f32, f32)>,
    /// Centro de la gota.
    pub center: (f32, f32),
    /// Inclinación, en radianes.
    pub lean: f32,
    /// Opacidad de la gota; el botón se ve con el resto.
    pub glass_opacity: f32,
    /// Opacidad, escala y desenfoque de lo que lleva el botón.
    pub face_opacity: f32,
    /// Escala de lo que lleva el botón.
    pub face_scale: f32,
    /// Desenfoque de lo que lleva el botón.
    pub face_blur: f32,
    /// Opacidad de las acciones.
    pub content_opacity: f32,
    /// Escala de las acciones.
    pub content_scale: f32,
    /// Desenfoque de las acciones.
    pub content_blur: f32,
    /// Dónde cae la esquina superior izquierda de las acciones.
    pub content_origin: (f32, f32),
}

/// El menú compacto a medio abrir: de dónde sale, su gota y su contenido.
#[derive(Debug, Clone, PartialEq)]
pub struct DropdownDropMenu {
    /// Botón del que sale.
    pub trigger: Rect,
    /// Botón redondo con su `hover`, que se apaga mientras crece el cristal.
    pub button: Icon,
    /// Borde del botón.
    pub button_border: Color,
    /// Lo que lleva el botón, viajando con el centro de la gota.
    pub face: Icon,
    /// Gota entre el botón y el menú.
    pub frame: DropdownDropFrame,
    /// Menú asentado sin fondo, con sus filas.
    pub menu: Overlay,
    /// Tinte y borde del cristal de la gota.
    pub glass_tint: Color,
    pub glass_border: Color,
    /// Sombra bajo la gota.
    pub shadow: Shadow,
    /// Flexión al pulsar: escala y desplazamiento, como en el `submenu`.
    pub flex: (f32, f32, f32),
}
