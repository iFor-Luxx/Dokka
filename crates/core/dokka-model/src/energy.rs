//! Energía del equipo: alimentación, modo y apps que más gastan.

use std::path::PathBuf;

/// Cómo gasta el equipo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum EnergyMode {
    #[default]
    Automatic,
    LowPower,
    HighPower,
}

impl EnergyMode {
    /// En el orden en que salen en el menú.
    pub const ALL: [EnergyMode; 3] = [Self::Automatic, Self::LowPower, Self::HighPower];
}

/// App que está gastando mucha energía.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EnergyApp {
    pub name: String,
    pub executable: PathBuf,
}

/// Lo último que se sabe de la energía del equipo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EnergyState {
    pub plugged: bool,
    /// Minutos para cargarse del todo, si se saben.
    pub minutes_to_full: Option<u16>,
    /// `None` si Windows no deja leer ni cambiar el modo.
    pub mode: Option<EnergyMode>,
    pub apps: Vec<EnergyApp>,
}
