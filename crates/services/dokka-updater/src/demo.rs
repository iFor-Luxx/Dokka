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

const DEMO_BODY: &str = "## Novedades ✨

Dokka se actualiza con mejoras de batería y una barra de tareas que libera su espacio cuando la ocultas.

## Próximamente

- Tema oscuro
- El asistente Dokka con tu propia IA

---

## Qué incluye

### 🔋 Batería

*La del equipo y la de tus accesorios inalámbricos, en la barra.*

* feat: leer baterías de accesorios con receptor USB in https://github.com/ejemplo/Dokka/commit/61733b0a86042d0304cde9d01b1695f877e2eb95
* feat: icono y panel de batería en la barra, con el nivel más detallado y el tiempo restante in https://github.com/ejemplo/Dokka/commit/8acb97e85e7eab20db276e7a21b81f062ef37f14
* feat: opciones de batería en Preferencias in https://github.com/ejemplo/Dokka/commit/3b03b7266bb733e1b4ff83092bda2bb7bb5764c7

### 🪟 Ventanas

* fix: las apps maximizadas llegan hasta el borde de abajo in https://github.com/ejemplo/Dokka/commit/ab209a7
* feat: el dock se esconde dejando una raya cuando una app ocupa la pantalla in https://github.com/ejemplo/Dokka/commit/d97d6ee

### 🔄 Actualizaciones

* feat: aviso con Más tarde e Instalar, y ventana con las novedades in https://github.com/ejemplo/Dokka/commit/eeab38c
* feat: descarga, comprobación de firma e instalación con un clic in https://github.com/ejemplo/Dokka/commit/1abd131

**Full Changelog**: https://github.com/ejemplo/Dokka/compare/v0.0.2...v9.9.9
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
