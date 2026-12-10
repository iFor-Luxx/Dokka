//! Panel de volumen estilo Tahoe: título con porcentaje, barra fina con
//! tirador en cápsula entre dos altavoces, sección de salidas si hay,
//! silenciar (con el componente `switch`) y ajustes separados por líneas.
//!
//! Con [`VolumeMixer`] lleva "Opciones avanzadas": se despliegan las apps que
//! suenan, cada una con su volumen, su silencio (pulsando su icono) y un
//! botón para la salida por la que se la quiere oír, que se elige en el
//! `dropdown_menu` compacto ([`volume_output_rows`]). [`volume_mixer`] da sus
//! piezas.
//!
//! No sabe de dónde sale el volumen: recibe el nivel de 0 a 1,
//! si está silenciado, las salidas activas y la zona bajo el cursor.
//! `tiles` vacío; el resaltado oculto es de tamaño cero para no
//! reconstruir capas. El deslizador es el componente `slider`
//! (cuatro planos, sin puntos): la geometría vive en `layout` y el dibujo,
//! el golpe y el arrastre salen de él.

mod hit;
mod icons;
mod layout;
mod mixer;
mod props;
mod rows;
mod view;

pub use crate::slider::Swell;
pub use crate::switch::Lens;
pub use hit::{volume_app_value, volume_panel_hit, volume_slider_value};
pub use icons::VolumePanelIcons;
pub use mixer::{
    volume_output_button, volume_output_choice, volume_output_menu_bounds, volume_output_rows,
};
pub use props::{AppVolume, VolumeMixer, VolumePanelHit, VolumePanelProps};
pub use view::{
    VolumeMixerParts, volume_mixer, volume_panel, volume_panel_lenses, volume_panel_size,
};
