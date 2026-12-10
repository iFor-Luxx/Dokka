//! Panel de batería que cuelga de la barra, como el de macOS Tahoe: un solo
//! cristal con el porcentaje del equipo, de dónde se alimenta y los ajustes.
//! En lista añade los modos de energía, los aparatos y las apps que más gastan;
//! en anillos, una rejilla con un anillo por aparato.

mod hit;
mod icons;
mod layout;
mod props;
mod rows;
mod texts;
mod view;

pub use hit::battery_hit;
pub use icons::BatteryPanelIcons;
pub use props::{BatteryHit, BatteryPanelProps};
pub use view::{battery_panel, battery_panel_size};
