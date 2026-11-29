//! Baterías del equipo y de sus accesorios, leídas en segundo plano.
#![allow(unsafe_code)]

mod reading;
mod receivers;
mod standard;
mod worker;

pub use worker::WindowsBatteries;
