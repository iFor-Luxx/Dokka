//! Mantener despierto (`SetThreadExecutionState`).
//!
//! La petición solo vale mientras vive el hilo que la hizo: un hilo
//! propio espera órdenes y mantiene el estado. Apagar es pedir solo
//! `ES_CONTINUOUS`. Al soltarlo se apaga, como pide Dokka (lo que Dokka
//! cambia en Windows se deshace al cerrar).

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};

use windows::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};

/// Guarda el hilo que mantiene el equipo despierto.
pub(crate) struct KeepAwake {
    commands: Option<Sender<bool>>,
    current: Arc<Mutex<bool>>,
    handle: Option<JoinHandle<()>>,
}

impl KeepAwake {
    /// Lanza el hilo en reposo (apagado).
    pub(crate) fn new() -> Self {
        let (commands, queue): (Sender<bool>, Receiver<bool>) = channel();
        let current = Arc::new(Mutex::new(false));
        let worker_current = Arc::clone(&current);
        let handle = thread::spawn(move || watch(&queue, &worker_current));
        Self {
            commands: Some(commands),
            current,
            handle: Some(handle),
        }
    }

    /// Último estado pedido; siempre disponible en cualquier equipo.
    pub(crate) fn is_on(&self) -> Option<bool> {
        self.current.lock().ok().map(|on| *on)
    }

    /// Pide encender o apagar y adelanta el valor local.
    pub(crate) fn set(&self, on: bool) {
        if let Ok(mut current) = self.current.lock() {
            *current = on;
        }
        if let Some(commands) = self.commands.as_ref() {
            let _ = commands.send(on);
        }
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        // Pide apagar, cierra el canal y espera al dueño para que
        // sea su hilo quien libere la petición.
        if let Some(commands) = self.commands.take() {
            let _ = commands.send(false);
        }
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        // Seguridad extra desde este hilo (no mantiene nada nuevo).
        // SAFETY: pide solo `ES_CONTINUOUS`, que libera la petición de
        // este hilo sin tocar memoria.
        unsafe {
            SetThreadExecutionState(ES_CONTINUOUS);
        }
    }
}

/// Bucle dueño de la petición: aplica cada orden y al salir libera.
fn watch(queue: &Receiver<bool>, current: &Arc<Mutex<bool>>) {
    for on in queue.iter() {
        apply(on);
        if let Ok(mut current) = current.lock() {
            *current = on;
        }
    }
    apply(false);
}

/// Pide o libera el estado despierto desde el hilo dueño.
fn apply(on: bool) {
    let flags = if on {
        ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    // SAFETY: solo combina banderas válidas; no toca memoria.
    unsafe {
        SetThreadExecutionState(flags);
    }
}
