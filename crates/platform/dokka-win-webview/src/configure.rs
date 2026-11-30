//! Ajustes del visor: host virtual, límites y avisos de cierre.
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{
    GetClientRect, SW_SHOW, SetForegroundWindow, ShowWindow,
};
use windows::core::{Interface, PCWSTR, PWSTR, w};

use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_COLOR, COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW, ICoreWebView2,
    ICoreWebView2_3, ICoreWebView2Controller, ICoreWebView2Controller2,
};
use webview2_com::{
    CoTaskMemPWSTR, NavigationStartingEventHandler, NewWindowRequestedEventHandler,
    WebMessageReceivedEventHandler, WindowCloseRequestedEventHandler,
};

use crate::host_window::{self, Shared};
use crate::paths;

/// Aviso de la página: ya está lista para mostrarse.
const READY: &str = "listo";

/// Nombre virtual que sirve la carpeta de páginas.
const HOST_PREFIX: &str = "https://onboarding.dokka";

/// Aplica límites, sirve la carpeta y muestra la ventana.
pub(crate) fn show(
    shared: &Shared,
    controller: &ICoreWebView2Controller,
    core: &ICoreWebView2,
    pages: &str,
) {
    limit_settings(core);
    if clear_background(controller).is_err() {
        fail(shared, "no se pudo dejar ver la pantalla");
        return;
    }
    if map_host(core, w!("onboarding.dokka"), pages).is_err() {
        fail(shared, "no se pudo servir la carpeta del recorrido");
        return;
    }
    watch_close(shared, core);
    watch_messages(shared, core);
    let captures = paths::user_data_dir().map(|dir| dir.join("captura"));
    let captured = captures
        .is_some_and(|dir| map_host(core, w!("captura.dokka"), &dir.to_string_lossy()).is_ok());
    if !captured {
        fail(shared, "no se pudo servir el fondo del recorrido");
        return;
    }
    cancel_popups(core);
    keep_inside_host(core);
    if navigate(core).is_err() {
        fail(shared, "no se pudo abrir la página del recorrido");
        return;
    }
    // La ventana se muestra cuando la página avisa de que está lista.
    resize(controller, hwnd_of(shared));
}

/// Sin fondo propio: donde la página no pinta se ve la pantalla real.
fn clear_background(controller: &ICoreWebView2Controller) -> windows::core::Result<()> {
    let controller: ICoreWebView2Controller2 = controller.cast()?;
    // SAFETY: el visor sigue vivo y el color va por valor.
    unsafe {
        controller.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
            A: 0,
            R: 0,
            G: 0,
            B: 0,
        })
    }
}

fn blur_screen(shared: &Shared) {
    if let Ok(slot) = shared.try_borrow()
        && let Some(backdrop) = slot.backdrop.as_ref()
        && let Err(error) = backdrop.blur()
    {
        eprintln!("Dokka no pudo difuminar la pantalla: {error}");
    }
}

/// Sin menú contextual, sin zoom, sin barra de estado y sin herramientas
/// en la versión publicada.
fn limit_settings(core: &ICoreWebView2) {
    // SAFETY: `core` vive en este hilo y sigue válida durante la llamada.
    let settings = unsafe { core.Settings() };
    if let Ok(settings) = settings {
        // SAFETY: los ajustes pertenecen al visor recién creado.
        unsafe {
            let _ = settings.SetAreDefaultContextMenusEnabled(false);
            let _ = settings.SetIsStatusBarEnabled(false);
            let _ = settings.SetIsZoomControlEnabled(false);
            if !cfg!(debug_assertions) {
                let _ = settings.SetAreDevToolsEnabled(false);
            }
        }
    }
}

/// Sirve una carpeta como un host virtual.
fn map_host(
    core: &ICoreWebView2,
    host: PCWSTR,
    folder_path: &str,
) -> Result<(), windows::core::Error> {
    // SAFETY: `core` sigue viva; la carpeta existe porque se comprobó al abrir.
    unsafe {
        let core3: ICoreWebView2_3 = core.cast()?;
        let folder = CoTaskMemPWSTR::from(folder_path);
        core3.SetVirtualHostNameToFolderMapping(
            host,
            *folder.as_ref().as_pcwstr(),
            COREWEBVIEW2_HOST_RESOURCE_ACCESS_KIND_ALLOW,
        )
    }
}

/// Abre la página inicial dentro del host virtual.
fn navigate(core: &ICoreWebView2) -> Result<(), windows::core::Error> {
    // SAFETY: `core` sigue viva y la dirección es del host propio.
    unsafe {
        let url = CoTaskMemPWSTR::from("https://onboarding.dokka/index.html");
        core.Navigate(*url.as_ref().as_pcwstr())
    }
}

/// `window.close()` desde la página cierra la ventana, sin cerrar Dokka.
fn watch_close(shared: &Shared, core: &ICoreWebView2) {
    let owned = std::rc::Rc::clone(shared);
    let handler = WindowCloseRequestedEventHandler::create(Box::new(move |_, _| {
        host_window::destroy(&owned);
        Ok(())
    }));
    // SAFETY: el visor guarda el aviso mientras vive.
    unsafe {
        let mut token = 0_i64;
        let _ = core.add_WindowCloseRequested(&handler, &mut token);
    }
}

/// La página avisa con `listo` al arrancar; el resto es lo elegido.
/// Solo llega del host propio porque no se navega fuera de él.
fn watch_messages(shared: &Shared, core: &ICoreWebView2) {
    let owned = std::rc::Rc::clone(shared);
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut raw = PWSTR::null();
        // SAFETY: `raw` es escribible y Windows reserva la cadena.
        if unsafe { args.TryGetWebMessageAsString(&mut raw) }.is_ok() {
            let text = CoTaskMemPWSTR::from(raw).to_string();
            if text == READY {
                show_window(&owned);
                blur_screen(&owned);
            } else if let Ok(mut slot) = owned.try_borrow_mut() {
                slot.choices = Some(text);
            }
        }
        Ok(())
    }));
    // SAFETY: el visor guarda el aviso mientras vive.
    unsafe {
        let mut token = 0_i64;
        let _ = core.add_WebMessageReceived(&handler, &mut token);
    }
}

/// Los enlaces con ventana nueva se cancelan: todo vive en la misma ventana.
fn cancel_popups(core: &ICoreWebView2) {
    let handler = NewWindowRequestedEventHandler::create(Box::new(move |_, args| {
        if let Some(args) = args {
            // SAFETY: los argumentos pertenecen a este aviso.
            unsafe {
                let _ = args.SetHandled(true);
            }
        }
        Ok(())
    }));
    // SAFETY: el visor guarda el aviso mientras vive.
    unsafe {
        let mut token = 0_i64;
        let _ = core.add_NewWindowRequested(&handler, &mut token);
    }
}

/// Solo navega dentro del host virtual; lo demás se cancela.
fn keep_inside_host(core: &ICoreWebView2) {
    let handler = NavigationStartingEventHandler::create(Box::new(move |_, args| {
        let allowed = args.as_ref().is_some_and(|args| {
            // SAFETY: los argumentos pertenecen a este aviso.
            let mut raw = PWSTR::null();
            // SAFETY: `raw` es escribible y Windows reserva la cadena.
            let uri = if unsafe { args.Uri(&mut raw) }.is_ok() {
                CoTaskMemPWSTR::from(raw).to_string()
            } else {
                String::new()
            };
            uri.starts_with(HOST_PREFIX)
        });
        if !allowed && let Some(args) = args {
            // SAFETY: los argumentos pertenecen a este aviso.
            unsafe {
                let _ = args.SetCancel(true);
            }
        }
        Ok(())
    }));
    // SAFETY: el visor guarda el aviso mientras vive.
    unsafe {
        let mut token = 0_i64;
        let _ = core.add_NavigationStarting(&handler, &mut token);
    }
}

/// Ajusta el visor al tamaño de la ventana.
fn resize(controller: &ICoreWebView2Controller, hwnd: HWND) {
    if hwnd.is_invalid() {
        return;
    }
    // SAFETY: la ventana es propia y el rectángulo es escribible.
    unsafe {
        let mut area = RECT::default();
        if GetClientRect(hwnd, &mut area).is_err() {
            return;
        }
        let _ = controller.SetBounds(RECT {
            left: 0,
            top: 0,
            right: area.right - area.left,
            bottom: area.bottom - area.top,
        });
        let _ = controller.SetIsVisible(true);
    }
}

/// Muestra la ventana a pantalla completa, ya sin blanco intermedio.
fn show_window(shared: &Shared) {
    let hwnd = hwnd_of(shared);
    if hwnd.is_invalid() {
        return;
    }
    host_window::place_fullscreen(hwnd);
    // SAFETY: la ventana es propia y ya tiene el visor listo.
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOW);
        let _ = SetForegroundWindow(hwnd);
    }
}

/// Ventana actual o inválida si ya se cerró.
fn hwnd_of(shared: &Shared) -> HWND {
    shared
        .try_borrow()
        .map(|slot| slot.hwnd)
        .unwrap_or_default()
}

/// Avisa en español y no deja ventana en blanco.
fn fail(shared: &Shared, reason: &str) {
    eprintln!("Dokka no pudo mostrar el recorrido: {reason}");
    host_window::destroy(shared);
}
