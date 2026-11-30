//! Visor del recorrido: crea la ventana y arranca WebView2 sin esperar.
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::mpsc::{self, Sender};
use std::time::Duration;

use dokka_contracts::{ContractError, OnboardingWindow};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Controller,
};
use webview2_com::{
    CoTaskMemPWSTR, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler,
};
use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};
use windows::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetProcessDpiAwarenessContext,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetMessageW, MSG, TranslateMessage,
};
use windows::core::PCWSTR;

use crate::configure;
use crate::desktop;
use crate::host_window::{self, Shared, Slot};
use crate::paths;

/// Lo que se le entrega a Dokka para seguir: lo elegido, si lo hay.
pub(crate) type Outcome = Result<Option<String>, ContractError>;

/// Lo que tardan las ventanas en terminar de minimizarse.
const WINDOWS_LEAVE: Duration = Duration::from_millis(700);

/// Recorrido inicial a pantalla completa.
#[derive(Default)]
pub struct OnboardingViewer;

impl OnboardingViewer {
    /// Visor aún sin ventana; `run` la crea.
    pub fn new() -> Self {
        Self
    }
}

impl OnboardingWindow for OnboardingViewer {
    fn run(&mut self, pages: &Path) -> Result<Option<String>, ContractError> {
        // En un hilo propio: su cola y su cristal no estorban a los de Dokka, y
        // la bienvenida sigue abierta mientras Dokka arranca en el principal.
        let (sender, receiver) = mpsc::channel();
        let pages = pages.to_path_buf();
        std::thread::spawn(move || {
            let outcome = show(&pages, &sender);
            // Si ya se avisó al llegar a la bienvenida, esto no lo lee nadie.
            let _ = sender.send(outcome);
        });
        receiver
            .recv()
            .unwrap_or_else(|_| Err(ContractError::Failed("el recorrido se detuvo".to_owned())))
    }
}

/// Muestra el recorrido en este hilo y espera a que se cierre.
fn show(pages: &Path, ready: &Sender<Outcome>) -> Outcome {
    let shared: Shared = Rc::new(RefCell::new(Slot::empty()));
    if let Ok(mut slot) = shared.try_borrow_mut() {
        slot.ready = Some(ready.clone());
    }
    if !pages.join("index.html").is_file() {
        return Err(ContractError::NotFound);
    }
    let Some(data_dir) = paths::user_data_dir() else {
        return Err(ContractError::Failed(
            "no se encontró la carpeta local de datos".to_owned(),
        ));
    };
    let capture_dir = data_dir.join("captura");
    std::fs::create_dir_all(&capture_dir).map_err(|_| {
        ContractError::Failed("no se pudo preparar la carpeta local de datos".to_owned())
    })?;
    // SAFETY: solo declara el DPI y el modelo de hilos del proceso; si ya
    // estaban declarados, el aviso se ignora.
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
    }
    // Aún no hay nada de Dokka en marcha: esperar aquí no congela nada.
    desktop::minimize_open_windows();
    std::thread::sleep(WINDOWS_LEAVE);
    let capture = capture_dir.join("pantalla.bmp");
    desktop::capture_screen(&capture).map_err(ContractError::Failed)?;
    let opened = host_window::create_window(&shared)
        .map_err(|error| ContractError::Failed(format!("no se pudo abrir la ventana: {error}")));
    if opened.is_ok() {
        start_environment(&shared, pages.to_path_buf(), data_dir);
        wait_until_closed(&shared);
    }
    // La foto de la pantalla no se queda guardada.
    let _ = std::fs::remove_file(&capture);
    opened?;
    let choices = shared
        .try_borrow_mut()
        .ok()
        .and_then(|mut slot| slot.choices.take());
    Ok(choices)
}

/// Atiende los mensajes hasta que la ventana desaparezca.
fn wait_until_closed(shared: &Shared) {
    let mut message = MSG::default();
    while shared
        .try_borrow()
        .is_ok_and(|slot| !slot.hwnd.is_invalid())
    {
        // SAFETY: `message` es escribible y se despacha recién rellenado.
        unsafe {
            if GetMessageW(&mut message, None, 0, 0).0 <= 0 {
                return;
            }
            let _ = TranslateMessage(&message);
            DispatchMessageW(&message);
        }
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
