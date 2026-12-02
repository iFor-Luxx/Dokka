//! Ahorro de energía (sin API pública de escritura).
//!
//! Lectura con `PowerManager::EnergySaverStatus()`: `On` es encendido,
//! `Off` es apagado y el resto (`Disabled`, `Uninitialized`...) es no
//! disponible. Escritura con `powercfg` en el hilo propio y sin ventana:
//! `100` enciende siempre con batería y `0` lo apaga. Es el único
//! interruptor "con riesgo" (ver README): toca el plan activo.

use std::os::windows::process::CommandExt;
use std::process::Command;

use windows::System::Power::{EnergySaverStatus, PowerManager};

/// Lee el ahorro de energía; `None` si Windows no lo da.
pub(crate) fn read() -> Option<bool> {
    let status = PowerManager::EnergySaverStatus().ok()?;
    match status {
        EnergySaverStatus::On => Some(true),
        EnergySaverStatus::Off => Some(false),
        _ => None,
    }
}

/// Pide el cambio con `powercfg`; tarda y va en el hilo propio.
pub(crate) fn set(on: bool) -> Result<(), String> {
    // 100 = encender siempre con batería, 0 = nunca.
    let threshold = if on { "100" } else { "0" };
    run_hidden(
        "powercfg",
        &[
            "/setdcvalueindex",
            "SCHEME_CURRENT",
            "SUB_ENERGYSAVER",
            "ESBATTTHRESHOLD",
            threshold,
        ],
    )?;
    run_hidden("powercfg", &["/setactive", "SCHEME_CURRENT"])?;
    Ok(())
}

/// Ejecuta un comando sin ventana y devuelve error con su salida.
fn run_hidden(program: &str, args: &[&str]) -> Result<(), String> {
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let output = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|error| format!("no se pudo lanzar {program}: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        let detail = String::from_utf8_lossy(&output.stderr).trim().to_owned();
        if detail.is_empty() {
            Err(format!("{program} falló sin detalle"))
        } else {
            Err(format!("{program} falló: {detail}"))
        }
    }
}
