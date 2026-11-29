//! Panel de batería que cuelga de la barra, estilo Tahoe: un solo cristal
//! oscuro con título y dos estilos. Anillos: rejilla de 3 columnas con
//! anillo de 64, porcentaje y tipo/"Cargando"/"Hace N min". Lista: filas
//! con círculo de 34, nombre, detalle y porcentaje con batería. Sin
//! aparatos, solo el título. Sin interacción: no hay `hit`.

mod icons;
mod layout;
mod props;
mod texts;
mod view;

pub use icons::BatteryPanelIcons;
pub use props::BatteryPanelProps;
pub use view::{battery_panel, battery_panel_size};
