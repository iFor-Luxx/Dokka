//! Energía del equipo, leída en segundo plano.
#![allow(unsafe_code)]

mod energy_apps;
mod power_mode;
mod power_status;
mod worker;

pub use worker::WindowsEnergy;
