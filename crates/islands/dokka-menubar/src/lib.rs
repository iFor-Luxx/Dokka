//! Isla de la barra superior estilo macOS.

mod events;
mod gallery_badges;
mod logic;
mod motion;
mod painted;
mod state;
mod state_new;
mod view;

pub use events::MenubarAction;
pub use logic::{TrayKind, UpdateRequest, clock_text};
pub use painted::MenubarPainted;
pub use state::Menubar;
