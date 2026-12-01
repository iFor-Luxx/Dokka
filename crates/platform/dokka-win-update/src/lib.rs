//! Actualizaciones en Windows: red, firma y arranque del instalador.

mod download;
mod feed;
mod http;
mod install;
mod signature;
mod source;

pub use source::WindowsUpdateSource;
