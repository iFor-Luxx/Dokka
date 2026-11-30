//! Lo que la página le dice a Dokka: que está lista, lo elegido y que llegó a
//! la bienvenida. Solo llega del host propio porque no se navega fuera de él.
use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2;
use webview2_com::{CoTaskMemPWSTR, WebMessageReceivedEventHandler};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, HWND_TOPMOST, SM_CXSCREEN, SM_CYSCREEN, SW_SHOW, SetForegroundWindow,
    SetWindowPos, ShowWindow,
};
use windows::core::PWSTR;

use crate::host_window::{self, Shared};

const READY: &str = "listo";
const WELCOME: &str = "bienvenida";
/// Ventana de la bienvenida: la tarjeta (480 de ancho) y aire para su sombra.
const WELCOME_WIDTH: f32 = 720.0;
const WELCOME_HEIGHT: f32 = 680.0;
const BASE_DPI: f32 = 96.0;

pub(crate) fn watch_messages(shared: &Shared, core: &ICoreWebView2) {
    let owned = std::rc::Rc::clone(shared);
    let handler = WebMessageReceivedEventHandler::create(Box::new(move |_, args| {
        let Some(args) = args else {
            return Ok(());
        };
        let mut raw = PWSTR::null();
        // SAFETY: `raw` es escribible y Windows reserva la cadena.
        if unsafe { args.TryGetWebMessageAsString(&mut raw) }.is_ok() {
            match CoTaskMemPWSTR::from(raw).to_string() {
                text if text == READY => {
                    show_window(&owned);
                    blur_screen(&owned);
                }
                text if text == WELCOME => welcome(&owned),
                choices => {
                    if let Ok(mut slot) = owned.try_borrow_mut() {
                        slot.choices = Some(choices);
                    }
                }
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

fn show_window(shared: &Shared) {
    let hwnd = host_window::hwnd_of(shared);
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

fn blur_screen(shared: &Shared) {
    if let Ok(slot) = shared.try_borrow()
        && let Some(backdrop) = slot.backdrop.as_ref()
        && let Err(error) = backdrop.blur()
    {
        eprintln!("Dokka no pudo difuminar la pantalla: {error}");
    }
}

/// La bienvenida queda como una ventana pequeña y Dokka ya puede arrancar
/// debajo: se quita el cristal, se encoge y se entrega lo elegido.
fn welcome(shared: &Shared) {
    let hwnd = host_window::hwnd_of(shared);
    if hwnd.is_invalid() {
        return;
    }
    if let Ok(slot) = shared.try_borrow()
        && let Some(backdrop) = slot.backdrop.as_ref()
        && let Err(error) = backdrop.clear()
    {
        eprintln!("Dokka no pudo quitar el difuminado: {error}");
    }
    // Sin préstamo abierto: encoger avisa a la ventana, que lee el estado.
    // SAFETY: la ventana es propia y solo se leen medidas.
    unsafe {
        let scale = GetDpiForWindow(hwnd) as f32 / BASE_DPI;
        let screen = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        let width = ((WELCOME_WIDTH * scale).round() as i32).min(screen.0);
        let height = ((WELCOME_HEIGHT * scale).round() as i32).min(screen.1);
        let _ = SetWindowPos(
            hwnd,
            Some(HWND_TOPMOST),
            (screen.0 - width) / 2,
            (screen.1 - height) / 2,
            width,
            height,
            Default::default(),
        );
    }
    if let Ok(mut slot) = shared.try_borrow_mut()
        && let Some(ready) = slot.ready.take()
    {
        let _ = ready.send(Ok(slot.choices.take()));
    }
}
