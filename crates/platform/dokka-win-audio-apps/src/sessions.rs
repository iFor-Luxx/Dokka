//! Lista de sesiones de audio y cambio de volumen/silencio.
//!
//! Recorre las salidas de render activas (`IMMDeviceEnumerator` +
//! `IAudioSessionManager2`) y lee cada sesión con `IAudioSessionControl2`
//! y `ISimpleAudioVolume`. Omite sonidos del sistema, expiradas y proceso
//! propio.
//!
//! Agrupa por ejecutable (ver `groups.rs`).
//!
//! Volumen y silencio afectan a todas sus sesiones, y la salida se delega
//! en `route.rs` con
//! los pid de la app.

use std::collections::BTreeMap;

use dokka_contracts::{AudioApps, ContractError};
use dokka_model::AudioApp;
use windows::Win32::Foundation::S_OK;
use windows::Win32::Media::Audio::{
    AudioSessionStateExpired, DEVICE_STATE_ACTIVE, IAudioSessionControl, IAudioSessionControl2,
    IAudioSessionEnumerator, IAudioSessionManager2, IMMDevice, IMMDeviceEnumerator,
    ISimpleAudioVolume, MMDeviceEnumerator, eRender,
};
use windows::Win32::System::Com::{
    CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::core::Interface as _;

use super::groups::{Group, Session, session_key};

/// Apps con sonido de Windows (`AudioApps`).
#[derive(Debug, Default)]
pub struct WindowsAudioApps;

impl WindowsAudioApps {
    /// Crea la pieza; no abre nada hasta que se le pide la lista.
    pub fn new() -> Self {
        Self
    }
}

impl AudioApps for WindowsAudioApps {
    fn apps(&self) -> Result<Vec<AudioApp>, ContractError> {
        let mut groups: BTreeMap<String, Group> = BTreeMap::new();
        for session in list_sessions()? {
            let key = session_key(session.pid, &session.executable);
            match groups.get_mut(&key) {
                Some(group) => group.absorb(&session),
                None => _ = groups.insert(key.clone(), Group::first(&key, &session)),
            }
        }
        let mut items: Vec<AudioApp> = groups.into_values().map(Group::into_app).collect();
        items.sort_by(|a, b| (a.name.to_lowercase(), &a.id).cmp(&(b.name.to_lowercase(), &b.id)));
        Ok(items)
    }

    fn set_app_level(&self, id: &str, level: f32) -> Result<(), ContractError> {
        let level = level.clamp(0.0, 1.0);
        let applied: Vec<Result<(), ContractError>> = visit_sessions(|pid, volume| {
            if session_key(pid, &super::process::executable_of(pid)) != id {
                return None;
            }
            // SAFETY: el volumen es de una sesión viva; nulo = sin contexto.
            Some(unsafe {
                volume
                    .SetMasterVolume(level, std::ptr::null())
                    .map_err(|error| {
                        ContractError::Failed(format!("no se pudo cambiar el volumen: {error}"))
                    })
            })
        })?;
        if applied.is_empty() {
            return Err(ContractError::NotFound);
        }
        applied.into_iter().collect()
    }

    fn set_app_muted(&self, id: &str, muted: bool) -> Result<(), ContractError> {
        let applied: Vec<Result<(), ContractError>> = visit_sessions(|pid, volume| {
            if session_key(pid, &super::process::executable_of(pid)) != id {
                return None;
            }
            // SAFETY: el volumen es de una sesión viva; nulo = sin contexto.
            Some(unsafe {
                volume.SetMute(muted, std::ptr::null()).map_err(|error| {
                    ContractError::Failed(format!("no se pudo cambiar el silencio: {error}"))
                })
            })
        })?;
        if applied.is_empty() {
            return Err(ContractError::NotFound);
        }
        applied.into_iter().collect()
    }

    fn set_app_output(&self, id: &str, output: Option<&str>) -> Result<(), ContractError> {
        let mut pids: Vec<u32> = visit_sessions(|pid, _| {
            if session_key(pid, &super::process::executable_of(pid)) == id {
                Some(pid)
            } else {
                None
            }
        })?;
        pids.sort_unstable();
        pids.dedup();
        if pids.is_empty() {
            return Err(ContractError::NotFound);
        }
        super::route::set_app_output(&pids, output)
    }
}

/// Todas las sesiones con sonido, ya filtradas.
fn list_sessions() -> Result<Vec<Session>, ContractError> {
    visit_sessions(|pid, volume| {
        // SAFETY: el volumen es de una sesión viva; si no se lee se supone
        // máximo sin silenciar para no ocultar la app.
        let level = unsafe { volume.GetMasterVolume().unwrap_or(1.0) };
        // SAFETY: como arriba; distinto de cero es silenciado.
        let muted = unsafe { volume.GetMute().map(|mute| mute.0 != 0).unwrap_or(false) };
        Some(Session {
            pid,
            executable: super::process::executable_of(pid),
            level: level.clamp(0.0, 1.0),
            muted,
        })
    })
}

/// Pasa `visit` por cada sesión utilizable de las salidas activas.
fn visit_sessions<T>(
    mut visit: impl FnMut(u32, &ISimpleAudioVolume) -> Option<T>,
) -> Result<Vec<T>, ContractError> {
    let _com = init_com();
    // SAFETY: el id propio se lee sin opciones y no falla.
    let own_pid = unsafe { GetCurrentProcessId() };
    let mut items = Vec::new();
    for device in active_devices(&enumerator()?)? {
        // SAFETY: el dispositivo sigue vivo; si no expone sesiones se salta
        // esa salida sin ocultar a las demás.
        let manager: IAudioSessionManager2 = match unsafe { device.Activate(CLSCTX_ALL, None) } {
            Ok(manager) => manager,
            Err(_) => continue,
        };
        // SAFETY: el gestor sigue vivo; sin enumerador se salta esa salida.
        let sessions = match unsafe { manager.GetSessionEnumerator() } {
            Ok(sessions) => sessions,
            Err(_) => continue,
        };
        // SAFETY: el enumerador sigue vivo; sin recuento se salta la salida.
        let count = match unsafe { sessions.GetCount() } {
            Ok(count) => count,
            Err(_) => continue,
        };
        for index in 0..count {
            if let Some(item) = visit_one(&sessions, index, own_pid, &mut visit) {
                items.push(item);
            }
        }
    }
    Ok(items)
}

/// Visita una sesión; `None` si hay que omitirla o no interesa.
fn visit_one<T>(
    sessions: &IAudioSessionEnumerator,
    index: i32,
    own_pid: u32,
    visit: &mut impl FnMut(u32, &ISimpleAudioVolume) -> Option<T>,
) -> Option<T> {
    // SAFETY: el índice está dentro del recuento del enumerador vivo.
    let control: IAudioSessionControl = unsafe { sessions.GetSession(index).ok()? };
    // SAFETY: la sesión sigue viva; las expiradas no se tocan.
    if unsafe { control.GetState().ok()? } == AudioSessionStateExpired {
        return None;
    }
    let control2: IAudioSessionControl2 = control.cast().ok()?;
    // SAFETY: la sesión sigue viva; solo `S_OK` marca los sonidos del sistema
    // (`S_FALSE`, que también es éxito, significa que no lo es).
    if unsafe { control2.IsSystemSoundsSession() } == S_OK {
        return None;
    }
    // SAFETY: la sesión sigue viva; sin pid no se puede agrupar.
    let pid = unsafe { control2.GetProcessId().ok()? };
    if pid == own_pid {
        return None;
    }
    let volume: ISimpleAudioVolume = control.cast().ok()?;
    visit(pid, &volume)
}

/// Enumerador de audio documentado, sin agregación.
fn enumerator() -> Result<IMMDeviceEnumerator, ContractError> {
    // SAFETY: crea el enumerador de audio documentado, sin agregación.
    unsafe {
        CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).map_err(|error| {
            ContractError::Failed(format!("no se pudo enumerar el audio: {error}"))
        })
    }
}

/// Dispositivos de render activos.
fn active_devices(enumerator: &IMMDeviceEnumerator) -> Result<Vec<IMMDevice>, ContractError> {
    // SAFETY: enumera los puntos de render activos; si no hay ninguno,
    // Windows devuelve colección vacía, sin pánico.
    let collection = unsafe {
        enumerator
            .EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)
            .map_err(|error| {
                ContractError::Failed(format!("no se pudo listar las salidas: {error}"))
            })?
    };
    // SAFETY: el recuento y cada elemento vienen de la colección viva; un
    // punto roto se salta sin ocultar a los demás.
    unsafe {
        let count = collection.GetCount().map_err(|error| {
            ContractError::Failed(format!("no se pudo listar las salidas: {error}"))
        })?;
        let mut devices = Vec::new();
        for index in 0..count {
            if let Ok(device) = collection.Item(index) {
                devices.push(device);
            }
        }
        Ok(devices)
    }
}

/// Libera COM solo si este hilo lo inició.
pub(crate) struct ComGuard {
    owns: bool,
}

impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.owns {
            // SAFETY: este hilo inició COM con `CoInitializeEx` y sigue vivo.
            unsafe { CoUninitialize() };
        }
    }
}

/// Inicializa COM sin romper el apartamento existente.
pub(crate) fn init_com() -> ComGuard {
    // SAFETY: inicializa COM en este hilo sin opciones; el nulo pide los
    // valores por defecto.
    let code = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    ComGuard { owns: code.0 == 0 }
}
