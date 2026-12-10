//! Agrupación de sesiones por app (id, nombre, volumen mostrado).
//!
//! Una fila por ejecutable (`id` = ruta, o `pid:N` si no se conoce); el
//! volumen mostrado es el máximo de sus sesiones y figura silenciada solo si
//! todas lo están. Sin `unsafe`: solo suma texto y números.

use dokka_model::AudioApp;

/// Una sesión viva con sonido, ya filtrada.
pub(crate) struct Session {
    pub(crate) pid: u32,
    pub(crate) executable: String,
    pub(crate) level: f32,
    pub(crate) muted: bool,
}

/// Clave de agrupación: ruta del ejecutable, o `pid:N` si no se conoce.
pub(crate) fn session_key(pid: u32, executable: &str) -> String {
    if executable.is_empty() {
        format!("pid:{pid}")
    } else {
        executable.to_owned()
    }
}

/// Fila por app: agrega las sesiones de un mismo ejecutable.
pub(crate) struct Group {
    id: String,
    executable: String,
    pid: u32,
    pids: Vec<u32>,
    level: f32,
    muted: bool,
}

impl Group {
    pub(crate) fn first(id: &str, session: &Session) -> Self {
        Self {
            id: id.to_owned(),
            executable: session.executable.clone(),
            pid: session.pid,
            pids: vec![session.pid],
            level: session.level,
            muted: session.muted,
        }
    }

    /// El volumen mostrado es el máximo; silenciada si todas lo están.
    pub(crate) fn absorb(&mut self, session: &Session) {
        if session.level > self.level {
            self.level = session.level;
        }
        self.muted = self.muted && session.muted;
        if !self.pids.contains(&session.pid) {
            self.pids.push(session.pid);
        }
    }

    pub(crate) fn into_app(self) -> AudioApp {
        let name = if self.executable.is_empty() {
            format!("Proceso {}", self.pid)
        } else {
            super::process::display_name_of(&self.executable)
        };
        AudioApp {
            output: super::route::output_of(&self.pids),
            id: self.id,
            name,
            executable: self.executable,
            level: self.level,
            is_muted: self.muted,
        }
    }
}
