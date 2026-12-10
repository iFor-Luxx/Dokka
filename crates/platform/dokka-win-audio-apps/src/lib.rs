//! Volumen, silencio y salida de cada app que suena.
//!
//! La lista y el volumen usan la API oficial (`IMMDeviceEnumerator` +
//! sesiones por salida); la salida por app usa la clase sin documentar
//! `Windows.Media.Internal.AudioPolicyConfig` (ver `route.rs`). Pieza
//! aislada y apagable: si algo falla se devuelve error sin cerrar Dokka.
#![allow(unsafe_code)]

mod groups;
mod policy;
mod process;
mod route;
mod sessions;
mod vtable;

pub use sessions::WindowsAudioApps;
