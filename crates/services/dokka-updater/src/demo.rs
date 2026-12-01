//! Datos de ejemplo para ver la interfaz sin red.

use std::thread;
use std::time::Duration;

use dokka_contracts::UpdateSource;
use dokka_model::{UpdateFailure, UpdateRelease, Version};

/// Unos 8,8 MB para la barra de progreso de ejemplo.
const DEMO_SIZE_BYTES: u64 = 9_227_878;
/// Pasos de la descarga simulada (unos 4 s en total).
const DEMO_STEPS: u64 = 40;
const DEMO_STEP_DELAY: Duration = Duration::from_millis(100);

const DEMO_BODY: &str = "\
## Novedades ✨

Dokka se actualiza con mejoras de batería.

## Qué incluye

### 🔋 Batería

*Nuevo panel con el tiempo restante.*

- El icono muestra el nivel con más detalle
- El panel lista los accesorios conectados
";

/// Fuente falsa con una 9.9.9 estable para maquetas y ojo humano.
pub struct DemoSource;

impl DemoSource {
    /// Crea la fuente de ejemplo.
    pub fn new() -> Self {
        Self
    }

    fn demo_release() -> UpdateRelease {
        UpdateRelease {
            version: Version {
                major: 9,
                minor: 9,
                patch: 9,
            },
            is_test: false,
            body: DEMO_BODY.to_string(),
            notes: Vec::new(),
            installer_url: String::from("https://ejemplo.local/DokkaSetup.exe"),
            signature_url: String::from("https://ejemplo.local/DokkaSetup.exe.sig"),
            size_bytes: DEMO_SIZE_BYTES,
        }
    }
}

impl Default for DemoSource {
    fn default() -> Self {
        Self::new()
    }
}

impl UpdateSource for DemoSource {
    fn releases(&self) -> Result<Vec<UpdateRelease>, UpdateFailure> {
        Ok(vec![Self::demo_release()])
    }

    fn download(
        &self,
        release: &UpdateRelease,
        progress: &mut dyn FnMut(u64) -> bool,
    ) -> Result<bool, UpdateFailure> {
        let total = release.size_bytes;
        for step in 1..=DEMO_STEPS {
            thread::sleep(DEMO_STEP_DELAY);
            let received = total.saturating_mul(step) / DEMO_STEPS;
            if !progress(received) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn launch_installer(&self) -> Result<(), UpdateFailure> {
        Ok(())
    }
}
