//! Puerta pública: escucha la bandeja mientras vive.
//!
//! El arranque no bloquea: el hilo crea la ventana en segundo plano y un
//! fallo se sabrá con `startup_error` sin esperar. Al soltarlo se pide el
//! cierre sin esperar en la interfaz; el hilo destruye su ventana.
//! Si algo falla, la bandeja queda vacía: Dokka sigue funcionando.

use std::ffi::c_void;
use std::fmt;
use std::sync::{Arc, Mutex, mpsc};
use std::thread::{self, JoinHandle};

use dokka_contracts::{ContractError, SystemTray};
use dokka_model::{TrayItem, TrayItemId};
use dokka_scene::Bitmap;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

use crate::{state, window};

/// Escucha la bandeja mientras vive; al soltarlo Windows la atiende solo.
pub struct TrayHost {
    shared: Arc<Mutex<state::Shared>>,
    worker: Option<Worker>,
    /// Aviso del arranque mientras no se sabe si fue bien.
    pending: Option<mpsc::Receiver<Result<usize, String>>>,
    /// Ventana del hilo, una vez conocida; 0 si aún no se sabe.
    window_raw: usize,
    /// Motivo del arranque fallido, una vez conocido.
    failure: Option<String>,
}

struct Worker {
    thread: Option<JoinHandle<()>>,
}

impl fmt::Debug for TrayHost {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("TrayHost")
            .field("window_raw", &self.window_raw)
            .field("starting", &self.pending.is_some())
            .field("failure", &self.failure)
            .finish_non_exhaustive()
    }
}

impl fmt::Debug for Worker {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Worker")
            .field("running", &self.thread.is_some())
            .finish_non_exhaustive()
    }
}

impl TrayHost {
    /// Arranca sin bloquear: la ventana nace en el hilo en segundo plano.
    /// Un fallo se sabrá con `startup_error`; mientras tanto no hay iconos.
    pub fn start() -> Self {
        let shared = Arc::new(Mutex::new(state::Shared::new()));
        let (thread, waiting) = window::spawn(Arc::clone(&shared));
        Self {
            shared,
            worker: Some(Worker {
                thread: Some(thread),
            }),
            pending: Some(waiting),
            window_raw: 0,
            failure: None,
        }
    }

    /// Motivo del arranque fallido, si ya se sabe, sin bloquear.
    /// `None` mientras arranca o si fue bien.
    pub fn startup_error(&mut self) -> Option<&str> {
        self.poll_startup();
        self.failure.as_deref()
    }

    /// Recoge el aviso del hilo si ya llegó, sin esperar.
    fn poll_startup(&mut self) {
        if self.failure.is_some() || self.pending.is_none() {
            return;
        }
        let done = self
            .pending
            .as_ref()
            .and_then(|waiting| match waiting.try_recv() {
                Ok(done) => Some(done),
                Err(mpsc::TryRecvError::Empty) => None,
                Err(mpsc::TryRecvError::Disconnected) => {
                    Some(Err("la bandeja no pudo arrancar".to_owned()))
                }
            });
        let Some(done) = done else {
            return;
        };
        match done {
            Ok(raw) => {
                self.window_raw = raw;
                self.pending = None;
            }
            Err(reason) => {
                self.failure = Some(reason);
                self.pending = None;
                // Hilo ya terminado: se suelta sin esperar en la interfaz.
                self.worker = None;
            }
        }
    }

    /// Cambia cada vez que cambian los iconos, sus textos o sus imágenes.
    pub fn revision(&self) -> u64 {
        self.shared
            .lock()
            .ok()
            .map(|state| state.revision())
            .unwrap_or(0)
    }

    /// Imagen del icono; el mismo `Arc` mientras no cambie.
    pub fn icon(&self, id: TrayItemId) -> Option<Arc<Bitmap>> {
        self.shared
            .lock()
            .ok()
            .and_then(|state| state.image_for(id))
    }
}

impl SystemTray for TrayHost {
    fn items(&self) -> Vec<TrayItem> {
        self.shared
            .lock()
            .ok()
            .map(|state| state.items())
            .unwrap_or_default()
    }

    fn activate(&self, id: TrayItemId) -> Result<(), ContractError> {
        let target = self
            .shared
            .lock()
            .ok()
            .and_then(|state| state.click_for(id));
        let Some(target) = target else {
            return Err(ContractError::NotFound);
        };
        crate::click::press(&target, false)
    }

    fn open_menu(&self, id: TrayItemId) -> Result<(), ContractError> {
        let target = self
            .shared
            .lock()
            .ok()
            .and_then(|state| state.click_for(id));
        let Some(target) = target else {
            return Err(ContractError::NotFound);
        };
        crate::click::press(&target, true)
    }
}

impl Drop for TrayHost {
    fn drop(&mut self) {
        let worker = self.worker.take();
        let pending = self.pending.take();
        close_detached(worker, pending, self.window_raw);
    }
}

/// Pide el cierre sin esperar en la interfaz; el hilo destruye su ventana.
/// Si aún estaba arrancando, la espera la hace un hilo de cierre en
/// segundo plano para que apagar y encender rápido no deje dos ventanas.
fn close_detached(
    worker: Option<Worker>,
    pending: Option<mpsc::Receiver<Result<usize, String>>>,
    window_raw: usize,
) {
    let Some(worker) = worker else {
        drop(pending);
        return;
    };
    if let Some(waiting) = pending {
        thread::spawn(move || {
            let raw = waiting.recv().ok().and_then(|done| done.ok()).unwrap_or(0);
            post_close(raw);
            let Worker { thread } = worker;
            if let Some(thread) = thread {
                let _ = thread.join();
            }
        });
        return;
    }
    post_close(window_raw);
    // Se suelta el hilo sin esperar: él destruye su ventana y termina.
    drop(worker);
}

/// Pide al hilo que destruya su ventana; si ya terminó, no hace nada.
fn post_close(window_raw: usize) {
    if window_raw == 0 {
        return;
    }
    let window = HWND(window_raw as *mut c_void);
    if window.is_invalid() {
        return;
    }
    // SAFETY: avisa al hilo para que destruya su ventana; si ya terminó,
    // el aviso falla sin más.
    let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}
