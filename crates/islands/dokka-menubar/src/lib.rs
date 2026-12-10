//! Isla de la barra superior estilo macOS.

mod events;
mod logic;
mod motion;
mod painted;
mod painted_eq;
mod painted_snapshot;
mod state;
mod view;

pub use events::MenubarAction;
pub use logic::{HoverOutcome, HoverTimer, TrayKind, UpdateRequest, clock_text};
pub use painted::MenubarPainted;
pub use state::Menubar;
