//! Une las partes y cumple `UpdateSource`.

use std::sync::{Mutex, PoisonError};

use dokka_contracts::UpdateSource;
use dokka_model::{UpdateFailure, UpdateRelease};

use crate::download::{VerifiedInstaller, download_verified};
use crate::feed::fetch_releases;
use crate::install::launch_update;

/// Origen real: las publicaciones del repositorio de Dokka.
#[derive(Default)]
pub struct WindowsUpdateSource {
    ready: Mutex<Option<VerifiedInstaller>>,
}

impl WindowsUpdateSource {
    pub fn new() -> Self {
        Self::default()
    }
}

impl UpdateSource for WindowsUpdateSource {
    fn releases(&self) -> Result<Vec<UpdateRelease>, UpdateFailure> {
        fetch_releases()
    }

    fn download(
        &self,
        release: &UpdateRelease,
        progress: &mut dyn FnMut(u64) -> bool,
    ) -> Result<bool, UpdateFailure> {
        let mut ready = self.ready.lock().unwrap_or_else(PoisonError::into_inner);
        // Se suelta el anterior antes: su archivo sigue bloqueado mientras viva.
        *ready = None;
        *ready = download_verified(release, progress)?;
        Ok(ready.is_some())
    }

    fn launch_installer(&self) -> Result<(), UpdateFailure> {
        let ready = self.ready.lock().unwrap_or_else(PoisonError::into_inner);
        let installer = ready
            .as_ref()
            .ok_or_else(|| UpdateFailure::Other("no hay instalador descargado".to_owned()))?;
        launch_update(installer)
    }
}
