//! Lleva la actualización en un hilo propio sin bloquear la interfaz.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::thread;

use dokka_contracts::{UpdateSource, Updates};
use dokka_model::{UpdateStatus, Version};

use crate::worker;

/// Orden que el hilo atiende por orden de llegada.
pub(crate) enum Command {
    Check,
    SetPreferences {
        automatic: bool,
        test_versions: bool,
    },
    Install,
}

/// Estado compartido y canal al hilo; soltarlo apaga el hilo.
pub struct Updater {
    state: Arc<Mutex<UpdateStatus>>,
    sender: Mutex<Option<mpsc::Sender<Command>>>,
    cancel: Arc<AtomicBool>,
}

impl Updater {
    /// Arranca el hilo con la fuente y la versión actual.
    pub fn start(source: Box<dyn UpdateSource>, current: Version) -> Self {
        let state = Arc::new(Mutex::new(UpdateStatus::Idle));
        let cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = mpsc::channel();
        let worker_state = Arc::clone(&state);
        let worker_cancel = Arc::clone(&cancel);
        match thread::Builder::new()
            .name("dokka-updater".into())
            .spawn(move || worker::run(rx, source, current, worker_state, worker_cancel))
        {
            Ok(_handle) => Self {
                state,
                sender: Mutex::new(Some(tx)),
                cancel,
            },
            Err(err) => {
                eprintln!("dokka-updater: no se pudo iniciar el hilo: {err}");
                Self {
                    state,
                    sender: Mutex::new(None),
                    cancel,
                }
            }
        }
    }

    fn send(&self, command: Command) {
        let guard = match self.sender.lock() {
            Ok(guard) => guard,
            Err(_) => {
                eprintln!("dokka-updater: estado interno no disponible");
                return;
            }
        };
        let Some(tx) = guard.as_ref() else {
            eprintln!("dokka-updater: hilo no disponible");
            return;
        };
        if tx.send(command).is_err() {
            eprintln!("dokka-updater: el hilo terminó");
        }
    }
}

impl Updates for Updater {
    fn status(&self) -> UpdateStatus {
        match self.state.lock() {
            Ok(state) => state.clone(),
            Err(_) => UpdateStatus::Idle,
        }
    }

    fn check(&self) {
        self.send(Command::Check);
    }

    fn set_preferences(&self, automatic: bool, test_versions: bool) {
        self.send(Command::SetPreferences {
            automatic,
            test_versions,
        });
    }

    fn install(&self) {
        self.send(Command::Install);
    }

    fn cancel(&self) {
        let downloading = match self.state.lock() {
            Ok(state) => matches!(*state, UpdateStatus::Downloading { .. }),
            Err(_) => false,
        };
        if downloading {
            self.cancel.store(true, Ordering::Relaxed);
        }
    }
}
