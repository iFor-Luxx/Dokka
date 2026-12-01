//! Servicio de actualizaciones de Dokka.

mod demo;
mod notes;
mod select;
mod updater;
mod worker;

pub use demo::DemoSource;
pub use notes::release_notes;
pub use select::pick_update;
pub use updater::Updater;
