//! Suscripciones a los avisos de Windows sobre lo que suena.
//!
//! Los manejadores solo despiertan al hilo del monitor con un aviso por el
//! canal; la relectura (sesiones, sesión actual y carátula) la sigue haciendo
//! el hilo. La línea de tiempo no se escucha: nada de lo que se muestra
//! avanza con ella.

use std::collections::HashMap;
use std::sync::mpsc::Sender;

use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
};
use windows::core::Result;

use crate::read_sessions::each_session;

/// Avisos del gestor (lista de sesiones y sesión actual).
pub(crate) struct ManagerSubscriptions {
    sessions_token: i64,
    current_token: i64,
}

/// Suscribe los dos avisos del gestor. Cada aviso solo despierta al hilo.
pub(crate) fn subscribe_manager(
    manager: &Manager,
    wake: &Sender<()>,
) -> Result<ManagerSubscriptions> {
    let sessions_wake = wake.clone();
    let sessions_token = manager.SessionsChanged(&TypedEventHandler::new(move |_, _| {
        let _ = sessions_wake.send(());
        Ok(())
    }))?;
    let current_wake = wake.clone();
    let current_token = manager.CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
        let _ = current_wake.send(());
        Ok(())
    }))?;
    Ok(ManagerSubscriptions {
        sessions_token,
        current_token,
    })
}

/// Quita los avisos del gestor. Los errores se ignoran: ya se está terminando.
pub(crate) fn unsubscribe_manager(manager: &Manager, subscriptions: &ManagerSubscriptions) {
    let _ = manager.RemoveSessionsChanged(subscriptions.sessions_token);
    let _ = manager.RemoveCurrentSessionChanged(subscriptions.current_token);
}

/// Avisos de una sesión (datos y estado de reproducción).
pub(crate) struct SessionSubscription {
    session: Session,
    media_token: i64,
    playback_token: i64,
}

/// Ajusta las suscripciones a las sesiones que hay ahora: suscribe las nuevas
/// y quita las que desaparecieron. Si una sesión falla al suscribir, se deja
/// para la relectura lenta de seguridad.
pub(crate) fn sync_session_subscriptions(
    manager: &Manager,
    subscribed: &mut HashMap<String, SessionSubscription>,
    wake: &Sender<()>,
) {
    let mut present = Vec::new();
    for session in each_session(manager) {
        let Ok(source) = session.SourceAppUserModelId() else {
            continue;
        };
        let source = source.to_string();
        present.push(source.clone());
        if subscribed.contains_key(&source) {
            continue;
        }
        match subscribe_session(&session, wake) {
            Ok(subscription) => {
                subscribed.insert(source, subscription);
            }
            Err(error) => {
                eprintln!("Avisos de música no disponibles para una sesión: {error}");
            }
        }
    }
    let gone: Vec<String> = subscribed
        .keys()
        .filter(|source| !present.iter().any(|active| active == *source))
        .cloned()
        .collect();
    for source in gone {
        if let Some(subscription) = subscribed.remove(&source) {
            unsubscribe_session(&subscription);
        }
    }
}

/// Quita todas las suscripciones de sesiones.
pub(crate) fn unsubscribe_sessions(subscribed: &mut HashMap<String, SessionSubscription>) {
    for (_, subscription) in subscribed.drain() {
        unsubscribe_session(&subscription);
    }
}

fn subscribe_session(session: &Session, wake: &Sender<()>) -> Result<SessionSubscription> {
    let media_wake = wake.clone();
    let media_token = session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
        let _ = media_wake.send(());
        Ok(())
    }))?;
    let playback_wake = wake.clone();
    let playback_token = session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
        let _ = playback_wake.send(());
        Ok(())
    }))?;
    Ok(SessionSubscription {
        session: session.clone(),
        media_token,
        playback_token,
    })
}

fn unsubscribe_session(subscription: &SessionSubscription) {
    let _ = subscription
        .session
        .RemoveMediaPropertiesChanged(subscription.media_token);
    let _ = subscription
        .session
        .RemovePlaybackInfoChanged(subscription.playback_token);
}
