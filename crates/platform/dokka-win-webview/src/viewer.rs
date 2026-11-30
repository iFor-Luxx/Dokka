//! Visor del recorrido: crea la ventana y arranca WebView2 sin esperar.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use dokka_contracts::{ContractError, OnboardingWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Controller,
};
use webview2_com::{
    CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::core::PCWSTR;

use crate::configure;
use crate::host_window::{self, Shared, Slot};
use crate::paths;

/// Recorrido inicial a pantalla completa; vive mientras corre el bucle.
pub struct OnboardingViewer {
    shared: Shared,
}

impl OnboardingViewer {
    /// Visor aún sin ventana; `open` la crea.
    pub fn new() -> Self {
        Self {
            shared: Rc::new(RefCell::new(Slot::empty())),
        }
    }
}

impl Default for OnboardingViewer {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for OnboardingViewer {
    fn drop(&mut self) {
        host_window::destroy(&self.shared);
    }
}

impl OnboardingWindow for OnboardingViewer {
    fn take_choices(&mut self) -> Option<String> {
        self.shared.try_borrow_mut().ok()?.message.take()
    }

    fn open(&mut self, pages: &Path) -> Result<(), ContractError> {
        if !pages.join("index.html").is_file() {
            return Err(ContractError::NotFound);
        }
        let Some(data_dir) = paths::user_data_dir() else {
            return Err(ContractError::Failed(
                "no se encontró la carpeta local de datos".to_owned(),
            ));
        };
        if std::fs::create_dir_all(&data_dir).is_err() {
            return Err(ContractError::Failed(
                "no se pudo preparar la carpeta local de datos".to_owned(),
            ));
        }
        // El hilo ya es STA; si otro lo inició antes, se ignora el aviso.
        // SAFETY: solo declara el modelo de hilos, sin desiniciar después.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        host_window::create_window(&self.shared).map_err(|error| {
            ContractError::Failed(format!("no se pudo abrir la ventana: {error}"))
        })?;
        start_environment(&self.shared, pages.to_path_buf(), data_dir);
        Ok(())
    }
}

/// Pide el entorno de WebView2 sin bloquear el hilo.
fn start_environment(shared: &Shared, pages: PathBuf, data_dir: PathBuf) {
    let pages_text = pages.to_string_lossy().into_owned();
    let data_text = data_dir.to_string_lossy().into_owned();
    let owned = Rc::clone(shared);
    let handler = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |result, environment| {
            if result.is_err() {
                fail(&owned, "no se pudo iniciar WebView2");
                return Ok(());
            }
            let Some(environment) = environment else {
                fail(&owned, "WebView2 no devolvió el entorno");
                return Ok(());
            };
            start_controller(&owned, &environment, &pages_text);
            Ok(())
        },
    ));
    let data_wide = CoTaskMemPWSTR::from(data_text.as_str());
    // SAFETY: las rutas viven durante la llamada; el aviso llega después.
    let started = unsafe {
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            *data_wide.as_ref().as_pcwstr(),
            None,
            &handler,
        )
    };
    if started.is_err() {
        fail(shared, "no se pudo iniciar WebView2");
    }
}

/// Pide el controlador sobre la ventana, también sin bloquear.
fn start_controller(
    shared: &Shared,
    environment: &webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2Environment,
    pages: &str,
) {
    let hwnd = shared
        .try_borrow()
        .map(|slot| slot.hwnd)
        .unwrap_or_default();
    if hwnd.is_invalid() {
        return;
    }
    let owned = Rc::clone(shared);
    let pages_text = pages.to_owned();
    let handler = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
        move |result, controller| {
            on_controller(&owned, result, controller, &pages_text);
            Ok(())
        },
    ));
    // SAFETY: la ventana es propia y el aviso llega a su mismo hilo.
    if unsafe { environment.CreateCoreWebView2Controller(hwnd, &handler) }.is_err() {
        fail(shared, "no se pudo crear el visor");
    }
}

/// Guarda el visor listo y muestra la página; si falla, no deja blanco.
fn on_controller(
    shared: &Shared,
    result: windows::core::Result<()>,
    controller: Option<ICoreWebView2Controller>,
    pages: &str,
) {
    if result.is_err() {
        fail(shared, "no se pudo crear el visor");
        return;
    }
    let Some(controller) = controller else {
        fail(shared, "WebView2 no devolvió el visor");
        return;
    };
    // SAFETY: el controlador acaba de crearse en este hilo.
    let core = match unsafe { controller.CoreWebView2() } {
        Ok(core) => core,
        Err(_) => {
            fail(shared, "no se pudo crear el visor");
            return;
        }
    };
    if let Ok(mut slot) = shared.try_borrow_mut() {
        slot.controller = Some(controller.clone());
        slot.core = Some(core.clone());
    }
    configure::show(shared, &controller, &core, pages);
}

/// Avisa en español y no deja ventana en blanco.
fn fail(shared: &Shared, reason: &str) {
    eprintln!("Dokka no pudo mostrar el recorrido: {reason}");
    host_window::destroy(shared);
}
