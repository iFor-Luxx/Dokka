use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::thread;
use std::time::Duration;

use dokka_model::NowPlayingInfo;
use dokka_scene::Bitmap;
use windows::Media::Control::GlobalSystemMediaTransportControlsSessionManager as Manager;
use windows::Win32::System::WinRT::{RO_INIT_MULTITHREADED, RoInitialize};
use windows::core::Result;

use crate::MediaSession;
use crate::media_refresh::RefreshState;
use crate::read_sessions::perform;
use crate::session_events::{
    SessionSubscription, subscribe_manager, sync_session_subscriptions, unsubscribe_manager,
    unsubscribe_sessions,
};

/// Espera entre relecturas cuando no hay avisos del sistema (sondeo).
const REFRESH: Duration = Duration::from_millis(700);
/// Relectura de seguridad con avisos suscritos: sin cambios el hilo duerme.
const SAFETY_REFRESH: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAction {
    Previous,
    Toggle,
    Next,
}

/// Vigila la reproducción desde un hilo aparte.
#[derive(Debug)]
pub struct MediaMonitor {
    commands: Sender<(String, MediaAction)>,
    wake: Sender<()>,
    updates: Receiver<Vec<MediaSession>>,
    current_updates: Receiver<Option<String>>,
    artwork_updates: Receiver<Option<Arc<Bitmap>>>,
    latest: Vec<MediaSession>,
    latest_current: Option<String>,
    latest_artwork: Option<Arc<Bitmap>>,
}

impl MediaMonitor {
    pub fn start() -> Self {
        let (commands, command_queue) = channel();
        let (wake, wake_queue) = channel();
        let (update_sender, updates) = channel();
        let (current_sender, current_updates) = channel();
        let (artwork_sender, artwork_updates) = channel();
        let watch_wake = wake.clone();
        // El hilo termina solo cuando se suelta este monitor.
        thread::spawn(move || {
            if let Err(error) = watch(
                &command_queue,
                &update_sender,
                &current_sender,
                &artwork_sender,
                &watch_wake,
                &wake_queue,
            ) {
                eprintln!("Controles de música no disponibles: {error}");
            }
        });
        Self {
            commands,
            wake,
            updates,
            current_updates,
            artwork_updates,
            latest: Vec::new(),
            latest_current: None,
            latest_artwork: None,
        }
    }

    /// Estado más reciente, sin esperar.
    pub fn sessions(&mut self) -> &[MediaSession] {
        if let Some(newest) = self.updates.try_iter().last() {
            self.latest = newest;
        }
        &self.latest
    }

    /// Lo que el sistema marca como sesión actual, sin esperar.
    ///
    /// Es la sesión que Windows elige (`GetCurrentSession`) con su título,
    /// artista y estado, en el tipo que espera la barra (`dokka_model`).
    /// Sin nada sonando devuelve `None`.
    pub fn current(&mut self) -> Option<NowPlayingInfo> {
        if let Some(newest) = self.updates.try_iter().last() {
            self.latest = newest;
        }
        if let Some(newest) = self.current_updates.try_iter().last() {
            self.latest_current = newest;
        }
        let source = self.latest_current.as_ref()?;
        self.latest
            .iter()
            .find(|media| &media.source == source)
            .map(MediaSession::now_playing)
    }

    /// Carátula de la canción actual, sin esperar.
    ///
    /// La lee el hilo del monitor solo cuando cambia la canción y reutiliza
    /// el mismo `Arc` mientras no cambia, para no repintar. Sin canción o
    /// sin miniatura devuelve `None`.
    pub fn artwork(&mut self) -> Option<Arc<Bitmap>> {
        if let Some(newest) = self.artwork_updates.try_iter().last() {
            self.latest_artwork = newest;
        }
        self.latest_artwork.clone()
    }

    pub fn send(&mut self, source: &str, action: MediaAction) {
        if action == MediaAction::Toggle {
            // Parte del estado más fresco y adelanta el icono sin esperar al hilo.
            let _ = self.sessions();
            for media in &mut self.latest {
                if media.source == source {
                    media.is_playing = !media.is_playing;
                }
            }
        }
        // Si el hilo ya terminó, la orden simplemente se pierde.
        let _ = self.commands.send((source.to_owned(), action));
        // Despierta al hilo aunque duerma en la relectura lenta.
        let _ = self.wake.send(());
    }
}

fn watch(
    commands: &Receiver<(String, MediaAction)>,
    updates: &Sender<Vec<MediaSession>>,
    current_updates: &Sender<Option<String>>,
    artwork_updates: &Sender<Option<Arc<Bitmap>>>,
    wake_sender: &Sender<()>,
    wake: &Receiver<()>,
) -> Result<()> {
    // SAFETY: inicializa Windows Runtime solo para este hilo, que vive con el proceso.
    unsafe { RoInitialize(RO_INIT_MULTITHREADED)? };
    let manager = Manager::RequestAsync()?.join()?;
    match subscribe_manager(&manager, wake_sender) {
        Ok(subscriptions) => {
            let result = watch_events(
                &manager,
                commands,
                updates,
                current_updates,
                artwork_updates,
                wake_sender,
                wake,
            );
            unsubscribe_manager(&manager, &subscriptions);
            result
        }
        Err(error) => {
            eprintln!("Avisos de música no disponibles, se usa sondeo: {error}");
            watch_polling(
                &manager,
                commands,
                updates,
                current_updates,
                artwork_updates,
            )
        }
    }
}

/// Hilo por eventos: duerme hasta que Windows avisa, llega una orden o toca
/// la relectura lenta de seguridad.
fn watch_events(
    manager: &Manager,
    commands: &Receiver<(String, MediaAction)>,
    updates: &Sender<Vec<MediaSession>>,
    current_updates: &Sender<Option<String>>,
    artwork_updates: &Sender<Option<Arc<Bitmap>>>,
    wake_sender: &Sender<()>,
    wake: &Receiver<()>,
) -> Result<()> {
    let mut subscribed: HashMap<String, SessionSubscription> = HashMap::new();
    sync_session_subscriptions(manager, &mut subscribed, wake_sender);
    let mut state = RefreshState::new();
    // Primera lectura inmediata para no esperar al primer aviso.
    if !state.refresh(manager, updates, current_updates, artwork_updates) {
        unsubscribe_sessions(&mut subscribed);
        return Ok(());
    }
    loop {
        // Con reintentos de carátula pendientes se espera poco, como antes.
        let wait = if state.artwork_tries > 0 {
            REFRESH
        } else {
            SAFETY_REFRESH
        };
        let _ = wake.recv_timeout(wait);
        // Vacía avisos acumulados para no releer de más.
        while wake.try_recv().is_ok() {}
        let (alive, saw_command) = drain_commands(manager, commands, &mut state);
        if !alive {
            unsubscribe_sessions(&mut subscribed);
            return Ok(());
        }
        if saw_command {
            // Sin leer de inmediato: la app aún no ha cambiado y esa
            // lectura antigua revertiría el icono adelantado. Si llega
            // otra orden antes de la siguiente lectura, sigue valiendo
            // esta misma obligación.
            let _ = wake.recv_timeout(REFRESH);
            while wake.try_recv().is_ok() {}
            if !drain_commands(manager, commands, &mut state).0 {
                unsubscribe_sessions(&mut subscribed);
                return Ok(());
            }
        }
        sync_session_subscriptions(manager, &mut subscribed, wake_sender);
        if !state.refresh(manager, updates, current_updates, artwork_updates) {
            unsubscribe_sessions(&mut subscribed);
            return Ok(());
        }
    }
}

/// Vacía las órdenes pendientes sin bloquear: el aviso ya despertó al hilo.
/// Devuelve si el lector sigue vivo y si llegó alguna orden.
fn drain_commands(
    manager: &Manager,
    commands: &Receiver<(String, MediaAction)>,
    state: &mut RefreshState,
) -> (bool, bool) {
    let mut saw_command = false;
    loop {
        match commands.try_recv() {
            Ok((source, action)) => {
                if let Err(error) = perform(manager, &source, action) {
                    eprintln!("No se pudo controlar la reproducción: {error}");
                }
                // La siguiente lectura se envía siempre para confirmar
                // el valor adelantado (o corregirlo si la app no obedeció).
                state.confirm_pending = true;
                saw_command = true;
            }
            Err(TryRecvError::Empty) => return (true, saw_command),
            Err(TryRecvError::Disconnected) => return (false, saw_command),
        }
    }
}

/// Sondeo de reserva si Windows no deja suscribirse a sus avisos.
fn watch_polling(
    manager: &Manager,
    commands: &Receiver<(String, MediaAction)>,
    updates: &Sender<Vec<MediaSession>>,
    current_updates: &Sender<Option<String>>,
    artwork_updates: &Sender<Option<Arc<Bitmap>>>,
) -> Result<()> {
    let mut state = RefreshState::new();
    loop {
        match commands.recv_timeout(REFRESH) {
            Ok((source, action)) => {
                if let Err(error) = perform(manager, &source, action) {
                    eprintln!("No se pudo controlar la reproducción: {error}");
                }
                // Sin leer de inmediato: la app aún no ha cambiado y esa
                // lectura antigua revertiría el icono adelantado. Si llega
                // otra orden antes de la siguiente lectura, sigue valiendo
                // esta misma obligación.
                state.confirm_pending = true;
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
        if !state.refresh(manager, updates, current_updates, artwork_updates) {
            return Ok(());
        }
    }
}
