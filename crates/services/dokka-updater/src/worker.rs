//! Bucle del hilo: busca, descarga e instala por orden.

use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use std::time::{Duration, Instant};

use dokka_contracts::UpdateSource;
use dokka_model::{UpdateStatus, Version};

use crate::notes::release_notes;
use crate::select::pick_update;
use crate::updater::Command;

/// Cada cuánto vuelve a buscar solo cuando sigue en automático.
const AUTO_INTERVAL: Duration = Duration::from_secs(24 * 60 * 60);

struct Context {
    source: Box<dyn UpdateSource>,
    current: Version,
    state: Arc<Mutex<UpdateStatus>>,
    cancel: Arc<AtomicBool>,
    receiver: mpsc::Receiver<Command>,
    has_preferences: bool,
    automatic: bool,
    test_versions: bool,
    next_auto: Option<Instant>,
}

pub(crate) fn run(
    receiver: mpsc::Receiver<Command>,
    source: Box<dyn UpdateSource>,
    current: Version,
    state: Arc<Mutex<UpdateStatus>>,
    cancel: Arc<AtomicBool>,
) {
    let mut ctx = Context {
        source,
        current,
        state,
        cancel,
        receiver,
        has_preferences: false,
        automatic: false,
        test_versions: false,
        next_auto: None,
    };
    loop {
        if ctx.has_preferences && ctx.automatic {
            if let Some(due) = ctx.next_auto {
                if Instant::now() >= due {
                    if !is_busy(&ctx.state) {
                        ctx.do_check();
                    }
                    ctx.next_auto = Some(Instant::now() + AUTO_INTERVAL);
                    continue;
                }
            }
            let timeout = match ctx.next_auto {
                Some(due) => due.saturating_duration_since(Instant::now()),
                None => AUTO_INTERVAL,
            };
            match ctx.receiver.recv_timeout(timeout) {
                Ok(command) => ctx.handle(command),
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match ctx.receiver.recv() {
                Ok(command) => ctx.handle(command),
                Err(_) => break,
            }
        }
    }
}

impl Context {
    fn handle(&mut self, command: Command) {
        match command {
            Command::Check => {
                if !is_busy(&self.state) {
                    self.do_check();
                }
            }
            Command::SetPreferences {
                automatic,
                test_versions,
            } => self.apply_preferences(automatic, test_versions),
            Command::Install => self.do_install(),
        }
    }

    /// Nada se busca hasta la primera llamada; luego decide si toca buscar.
    fn apply_preferences(&mut self, automatic: bool, test_versions: bool) {
        let first = !self.has_preferences;
        let old_automatic = self.automatic;
        let old_test = self.test_versions;
        self.has_preferences = true;
        self.automatic = automatic;
        self.test_versions = test_versions;

        if first {
            if automatic {
                if !is_busy(&self.state) {
                    self.do_check();
                }
                self.next_auto = Some(Instant::now() + AUTO_INTERVAL);
            }
            return;
        }
        if test_versions != old_test {
            if !is_busy(&self.state) {
                self.do_check();
            }
            if automatic {
                self.next_auto = Some(Instant::now() + AUTO_INTERVAL);
            }
            return;
        }
        if automatic && !old_automatic {
            if !is_busy(&self.state) {
                self.do_check();
            }
            self.next_auto = Some(Instant::now() + AUTO_INTERVAL);
        } else if !automatic {
            self.next_auto = None;
        }
    }

    fn do_check(&mut self) {
        set_state(&self.state, UpdateStatus::Checking);
        let releases = match self.source.releases() {
            Ok(releases) => releases,
            Err(failure) => {
                set_state(
                    &self.state,
                    UpdateStatus::Failed {
                        failure,
                        release: None,
                    },
                );
                return;
            }
        };
        match pick_update(self.current, &releases, self.test_versions) {
            None => set_state(&self.state, UpdateStatus::UpToDate),
            Some(mut release) => {
                release.notes = release_notes(&release.body);
                set_state(&self.state, UpdateStatus::Available(release));
            }
        }
    }

    fn do_install(&mut self) {
        let release = match get_state(&self.state) {
            UpdateStatus::Available(release) => release,
            UpdateStatus::Failed {
                release: Some(release),
                ..
            } => release,
            _ => return,
        };
        self.cancel.store(false, Ordering::Relaxed);
        set_state(
            &self.state,
            UpdateStatus::Downloading {
                release: release.clone(),
                received: 0,
            },
        );
        let state = Arc::clone(&self.state);
        let cancel = Arc::clone(&self.cancel);
        let progress_release = release.clone();
        let mut progress = |received: u64| -> bool {
            if cancel.load(Ordering::Relaxed) {
                return false;
            }
            set_state(
                &state,
                UpdateStatus::Downloading {
                    release: progress_release.clone(),
                    received,
                },
            );
            !cancel.load(Ordering::Relaxed)
        };
        match self.source.download(&release, &mut progress) {
            Err(failure) => set_state(
                &self.state,
                UpdateStatus::Failed {
                    failure,
                    release: Some(release),
                },
            ),
            Ok(false) => set_state(&self.state, UpdateStatus::Available(release)),
            Ok(true) => match self.source.launch_installer() {
                Ok(()) => set_state(&self.state, UpdateStatus::Installing(release)),
                Err(failure) => set_state(
                    &self.state,
                    UpdateStatus::Failed {
                        failure,
                        release: Some(release),
                    },
                ),
            },
        }
    }
}

fn is_busy(state: &Arc<Mutex<UpdateStatus>>) -> bool {
    match state.lock() {
        Ok(status) => matches!(
            *status,
            UpdateStatus::Checking
                | UpdateStatus::Downloading { .. }
                | UpdateStatus::Installing(_)
        ),
        Err(_) => false,
    }
}

fn get_state(state: &Arc<Mutex<UpdateStatus>>) -> UpdateStatus {
    match state.lock() {
        Ok(status) => status.clone(),
        Err(_) => UpdateStatus::Idle,
    }
}

fn set_state(state: &Arc<Mutex<UpdateStatus>>, next: UpdateStatus) {
    if let Ok(mut status) = state.lock() {
        *status = next;
    }
}
