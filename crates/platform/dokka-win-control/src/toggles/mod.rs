//! Los 6 interruptores del Centro de control.
//!
//! Cada uno vive en su archivo y falla solo: si no existe en el equipo,
//! `read` da `None` y `set` da `Err` sin tocar a los demás. Lo lento
//! (radios y `powercfg`) va en un hilo propio con cola; `read` solo lee
//! el último valor guardado. Tras cada `set`, el hilo relee ese interruptor.

mod airplane_mode;
mod battery_saver;
mod bluetooth;
mod dark_mode;
mod do_not_disturb;
mod keep_awake;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use dokka_contracts::{ContractError, SystemToggles};
use dokka_model::SystemToggle;
use keep_awake::KeepAwake;
use windows::Devices::Radios::Radio;
use windows::Win32::System::Registry::{
    HKEY_CURRENT_USER, REG_DWORD, RRF_RT_REG_DWORD, RegGetValueW, RegSetKeyValueW,
};
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::PCWSTR;

/// Órdenes al hilo lento: releer todo o cambiar uno (y releerlo).
#[derive(Debug, Clone, Copy)]
enum ToggleCommand {
    Refresh,
    Set(SystemToggle, bool),
}

/// Últimos valores conocidos y si ya hubo una lectura completa.
#[derive(Debug, Default)]
struct TogglesShared {
    states: Mutex<[Option<bool>; 6]>,
    done: Mutex<bool>,
}

/// Los 6 interruptores cumpliendo `dokka_contracts::SystemToggles`.
pub struct WinSystemToggles {
    commands: Sender<ToggleCommand>,
    shared: Arc<TogglesShared>,
    keep_awake: KeepAwake,
}

impl WinSystemToggles {
    /// Lanza el hilo lento, pide la primera lectura y empieza apagado.
    pub fn new() -> Self {
        let (commands, queue) = channel();
        let shared = Arc::new(TogglesShared::default());
        let worker_shared = Arc::clone(&shared);
        thread::spawn(move || watch(&queue, &worker_shared));
        let toggles = Self {
            commands,
            shared,
            keep_awake: KeepAwake::new(),
        };
        toggles.refresh();
        toggles
    }

    /// Guarda un estado si el cerrojo sigue válido.
    fn store(&self, toggle: SystemToggle, state: Option<bool>) {
        if let Ok(mut states) = self.shared.states.lock() {
            states[toggle.index()] = state;
        }
    }

    /// Lee la caché sin bloquear el hilo lento.
    fn cached(&self, toggle: SystemToggle) -> Option<bool> {
        self.shared
            .states
            .lock()
            .ok()
            .and_then(|states| states[toggle.index()])
    }

    /// `true` cuando ya hubo una lectura completa.
    fn has_initial(&self) -> bool {
        self.shared.done.lock().ok().is_some_and(|done| *done)
    }
}

impl Default for WinSystemToggles {
    fn default() -> Self {
        Self::new()
    }
}

impl SystemToggles for WinSystemToggles {
    fn read(&self, toggle: SystemToggle) -> Option<bool> {
        if toggle == SystemToggle::KeepAwake {
            return self.keep_awake.is_on();
        }
        self.cached(toggle)
    }

    fn refresh(&self) {
        let _ = self.commands.send(ToggleCommand::Refresh);
    }

    fn set(&self, toggle: SystemToggle, on: bool) -> Result<(), ContractError> {
        if toggle == SystemToggle::KeepAwake {
            self.keep_awake.set(on);
            return Ok(());
        }
        // Si ya se leyó una vez y sigue sin valor, el equipo no lo tiene.
        if self.has_initial() && self.cached(toggle).is_none() {
            return Err(ContractError::NotFound);
        }
        // Adelanta el valor para que el interruptor responda al momento;
        // el hilo lo confirma releyendo.
        self.store(toggle, Some(on));
        self.commands
            .send(ToggleCommand::Set(toggle, on))
            .map_err(|error| ContractError::Failed(error.to_string()))
    }
}

/// Bucle lento: una orden tras otra; cada fallo deja el anterior valor.
fn watch(queue: &Receiver<ToggleCommand>, shared: &Arc<TogglesShared>) {
    // SAFETY: prepara WinRT para este hilo; si ya lo estaba, se ignora.
    let _ = unsafe { RoInitialize(RO_INIT_MULTITHREADED) };
    let mut airplane_memory: airplane_mode::LastRadios = Vec::new();
    for command in queue.iter() {
        match command {
            ToggleCommand::Refresh => read_all(shared),
            ToggleCommand::Set(toggle, on) => {
                set_one(toggle, on, &mut airplane_memory);
                read_one(shared, toggle);
            }
        }
    }
}

/// Relee los 5 que guarda la caché (KeepAwake vive en su hilo).
fn read_all(shared: &Arc<TogglesShared>) {
    for toggle in SystemToggle::ALL {
        if toggle != SystemToggle::KeepAwake {
            read_one(shared, toggle);
        }
    }
    if let Ok(mut done) = shared.done.lock() {
        *done = true;
    }
}

/// Relee uno solo en el hilo lento.
fn read_one(shared: &Arc<TogglesShared>, toggle: SystemToggle) {
    let state = match toggle {
        SystemToggle::DarkMode => dark_mode::read(),
        SystemToggle::Bluetooth => bluetooth::read(),
        SystemToggle::AirplaneMode => airplane_mode::read(),
        SystemToggle::BatterySaver => battery_saver::read(),
        SystemToggle::DoNotDisturb => do_not_disturb::read(),
        SystemToggle::KeepAwake => None,
    };
    // KeepAwake no se guarda aquí.
    if toggle == SystemToggle::KeepAwake {
        return;
    }
    if let Ok(mut states) = shared.states.lock() {
        states[toggle.index()] = state;
    }
}

/// Cambia uno en el hilo lento; si falla, la relectura corrige la caché.
fn set_one(toggle: SystemToggle, on: bool, memory: &mut airplane_mode::LastRadios) {
    let result = match toggle {
        SystemToggle::DarkMode => dark_mode::set(on),
        SystemToggle::Bluetooth => bluetooth::set(on),
        SystemToggle::AirplaneMode => airplane_mode::set(on, memory),
        SystemToggle::BatterySaver => battery_saver::set(on),
        SystemToggle::DoNotDisturb => do_not_disturb::set(on),
        SystemToggle::KeepAwake => Ok(()),
    };
    let _ = result;
}

/// Todas las radios del equipo; vacío si no hay o falla el acceso.
pub(crate) fn all_radios() -> Vec<Radio> {
    let Ok(access) = Radio::RequestAccessAsync() else {
        return Vec::new();
    };
    let _ = access.join();
    let Ok(list) = Radio::GetRadiosAsync() else {
        return Vec::new();
    };
    let Ok(list) = list.join() else {
        return Vec::new();
    };
    let Ok(size) = list.Size() else {
        return Vec::new();
    };
    let mut radios = Vec::new();
    for index in 0..size {
        if let Ok(radio) = list.GetAt(index) {
            radios.push(radio);
        }
    }
    radios
}

/// Lee un `DWORD` de `HKCU`; `None` si falta o no es número.
pub(crate) fn registry_read_dword(subkey: PCWSTR, value: PCWSTR) -> Option<u32> {
    let mut data: u32 = 0;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: subclave y valor son cadenas estáticas válidas; el búfer
    // declara su tamaño y solo se lee si Windows dice que vino un `DWORD`.
    unsafe {
        if RegGetValueW(
            HKEY_CURRENT_USER,
            subkey,
            value,
            RRF_RT_REG_DWORD,
            None,
            Some(&mut data as *mut u32 as *mut core::ffi::c_void),
            Some(&mut size),
        )
        .is_ok()
        {
            Some(data)
        } else {
            None
        }
    }
}

/// Escribe un `DWORD` en `HKCU`; error en texto si Windows se niega.
pub(crate) fn registry_write_dword(subkey: PCWSTR, value: PCWSTR, data: u32) -> Result<(), String> {
    // SAFETY: subclave y valor son cadenas estáticas válidas; el dato es
    // un `u32` local cuyo tamaño se declara tal cual.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            subkey,
            value,
            REG_DWORD.0,
            Some(&data as *const u32 as *const core::ffi::c_void),
            size_of::<u32>() as u32,
        )
        .ok()
        .map_err(|error| format!("no se pudo guardar el ajuste: {error}"))
    }
}
