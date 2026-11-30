//! Ventana a pantalla completa del recorrido, sin cerrar Dokka.
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::mpsc::Sender;

use webview2_com::Microsoft::Web::WebView2::Win32::{ICoreWebView2, ICoreWebView2Controller};
use windows::Win32::Foundation::{
    ERROR_CLASS_ALREADY_EXISTS, GetLastError, HWND, LPARAM, LRESULT, RECT, WPARAM,
};
use windows::Win32::Graphics::Dwm::{DWMWA_USE_HOSTBACKDROPBRUSH, DwmSetWindowAttribute};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GWLP_USERDATA, GetClientRect, GetSystemMetrics,
    GetWindowLongPtrW, HWND_TOPMOST, IDC_ARROW, IsWindowVisible, KillTimer, LoadCursorW,
    RegisterClassExW, SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SetTimer, SetWindowLongPtrW,
    SetWindowPos, WM_CLOSE, WM_DESTROY, WM_NCDESTROY, WM_SIZE, WM_TIMER, WNDCLASSEXW,
    WS_EX_NOREDIRECTIONBITMAP, WS_EX_TOPMOST, WS_POPUP, WS_SYSMENU,
};
use windows::core::{BOOL, Error, w};

use crate::backdrop::Backdrop;
use crate::viewer::Outcome;

const SHOW_LIMIT_TIMER: usize = 1;
const SHOW_LIMIT_MILLISECONDS: u32 = 10_000;

/// Estado compartido entre la ventana y los avisos de WebView2.
pub(crate) struct Slot {
    pub hwnd: HWND,
    pub controller: Option<ICoreWebView2Controller>,
    pub core: Option<ICoreWebView2>,
    /// Cristal tras la página; sin él la pantalla se ve nítida.
    pub backdrop: Option<Backdrop>,
    /// Lo elegido en el recorrido, aún sin recoger.
    pub choices: Option<String>,
    /// Aviso a Dokka de que ya puede arrancar; se usa una sola vez.
    pub ready: Option<Sender<Outcome>>,
}

impl Slot {
    pub(crate) fn empty() -> Self {
        Self {
            hwnd: HWND::default(),
            controller: None,
            core: None,
            backdrop: None,
            choices: None,
            ready: None,
        }
    }
}

pub(crate) type Shared = Rc<RefCell<Slot>>;

/// Crea la ventana oculta a pantalla completa en el monitor principal.
pub(crate) fn create_window(shared: &Shared) -> Result<(), Error> {
    let class_name = w!("DokkaOnboarding");
    // SAFETY: las cadenas son estáticas y `wndproc` cumple la firma exigida.
    unsafe {
        let instance = GetModuleHandleW(None)?;
        let class = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wndproc),
            hInstance: instance.into(),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            lpszClassName: class_name,
            ..Default::default()
        };
        if RegisterClassExW(&class) == 0 && GetLastError() != ERROR_CLASS_ALREADY_EXISTS {
            return Err(Error::from_thread());
        }
        let (width, height) = screen_size();
        let window = CreateWindowExW(
            // Sin superficie propia: lo que la página deja libre se ve.
            WS_EX_TOPMOST | WS_EX_NOREDIRECTIONBITMAP,
            class_name,
            w!("Dokka"),
            WS_POPUP | WS_SYSMENU,
            0,
            0,
            width,
            height,
            None,
            None,
            Some(instance.into()),
            None,
        )?;
        // La ventana guarda una referencia propia; se suelta en `WM_NCDESTROY`.
        let owned = Box::new(Rc::clone(shared));
        SetWindowLongPtrW(window, GWLP_USERDATA, Box::into_raw(owned) as isize);
        // Deja que el cristal vea lo que hay detrás de la ventana.
        let enabled = BOOL::from(true);
        DwmSetWindowAttribute(
            window,
            DWMWA_USE_HOSTBACKDROPBRUSH,
            (&raw const enabled).cast(),
            size_of::<BOOL>() as u32,
        )?;
        let backdrop = Backdrop::attach(window)
            .inspect_err(|error| eprintln!("Dokka no pudo difuminar la pantalla: {error}"))
            .ok();
        if let Ok(mut slot) = shared.try_borrow_mut() {
            slot.hwnd = window;
            slot.backdrop = backdrop;
        }
        // Si la página nunca llega a pintar, no se espera para siempre.
        SetTimer(
            Some(window),
            SHOW_LIMIT_TIMER,
            SHOW_LIMIT_MILLISECONDS,
            None,
        );
        Ok(())
    }
}

/// Ventana actual o inválida si ya se cerró.
pub(crate) fn hwnd_of(shared: &Shared) -> HWND {
    shared
        .try_borrow()
        .map(|slot| slot.hwnd)
        .unwrap_or_default()
}

/// Destruye la ventana si sigue abierta; el resto se recoge en `WM_DESTROY`.
pub(crate) fn destroy(shared: &Shared) {
    let hwnd = match shared.try_borrow_mut() {
        Ok(mut slot) => {
            let hwnd = slot.hwnd;
            slot.hwnd = HWND::default();
            hwnd
        }
        Err(_) => return,
    };
    if hwnd.is_invalid() {
        return;
    }
    // SAFETY: `hwnd` era la ventana propia; si falla, se devuelve para reintentar.
    let destroyed = unsafe { DestroyWindow(hwnd) };
    if destroyed.is_err()
        && let Ok(mut slot) = shared.try_borrow_mut()
        && slot.hwnd.is_invalid()
    {
        slot.hwnd = hwnd;
    }
}

/// Tamaño del monitor principal en píxeles.
fn screen_size() -> (i32, i32) {
    // SAFETY: solo lee las medidas del monitor principal.
    unsafe {
        let from_metrics = (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN));
        if from_metrics.0 > 0 && from_metrics.1 > 0 {
            return from_metrics;
        }
        let monitor = MonitorFromWindow(HWND::default(), MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let width = info.rcMonitor.right - info.rcMonitor.left;
            let height = info.rcMonitor.bottom - info.rcMonitor.top;
            if width > 0 && height > 0 {
                return (width, height);
            }
        }
        (from_metrics.0.max(800), from_metrics.1.max(600))
    }
}

/// Recupera la referencia guardada en la ventana, sin tomarla.
fn shared_from(window: HWND) -> Option<Rc<RefCell<Slot>>> {
    // SAFETY: `GWLP_USERDATA` guarda el puntero dejado en `create_window`.
    let raw = unsafe { GetWindowLongPtrW(window, GWLP_USERDATA) } as *const Rc<RefCell<Slot>>;
    if raw.is_null() {
        return None;
    }
    // SAFETY: el puntero vive hasta `WM_NCDESTROY` y solo se lee aquí.
    unsafe { Some((*raw).clone()) }
}

unsafe extern "system" fn wndproc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_SIZE => {
            if let Some(shared) = shared_from(window)
                && let Ok(slot) = shared.try_borrow()
                && let Some(controller) = slot.controller.as_ref()
            {
                // SAFETY: la ventana recibe el mensaje y el rectángulo es escribible.
                unsafe {
                    let mut area = RECT::default();
                    if GetClientRect(window, &mut area).is_ok() {
                        let _ = controller.SetBounds(RECT {
                            left: 0,
                            top: 0,
                            right: area.right - area.left,
                            bottom: area.bottom - area.top,
                        });
                    }
                }
            }
            LRESULT(0)
        }
        WM_TIMER if wparam.0 == SHOW_LIMIT_TIMER => {
            // SAFETY: temporizador propio de esta ventana.
            let visible = unsafe {
                let _ = KillTimer(Some(window), SHOW_LIMIT_TIMER);
                IsWindowVisible(window).as_bool()
            };
            if !visible && let Some(shared) = shared_from(window) {
                eprintln!("Dokka no pudo mostrar el recorrido: la página no respondió");
                destroy(&shared);
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            if let Some(shared) = shared_from(window) {
                destroy(&shared);
            } else {
                // SAFETY: la ventana recibe su propio aviso de cierre.
                unsafe {
                    let _ = DestroyWindow(window);
                }
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            if let Some(shared) = shared_from(window)
                && let Ok(mut slot) = shared.try_borrow_mut()
            {
                if let Some(controller) = slot.controller.take() {
                    // SAFETY: el visor ya no se usa; se cierra su proceso.
                    unsafe {
                        let _ = controller.Close();
                    }
                }
                slot.core = None;
                slot.backdrop = None;
                slot.hwnd = HWND::default();
            }
            // SAFETY: Windows entrega argumentos válidos para este mensaje.
            unsafe { DefWindowProcW(window, message, wparam, lparam) }
        }
        WM_NCDESTROY => {
            // SAFETY: recupera la referencia guardada al crear la ventana.
            unsafe {
                let raw = GetWindowLongPtrW(window, GWLP_USERDATA) as *mut Rc<RefCell<Slot>>;
                if !raw.is_null() {
                    SetWindowLongPtrW(window, GWLP_USERDATA, 0);
                    drop(Box::from_raw(raw));
                }
                DefWindowProcW(window, message, wparam, lparam)
            }
        }
        // SAFETY: Windows entrega argumentos válidos para el mensaje atendido.
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}

/// Coloca la ventana a pantalla completa sin activarla (tras crearla).
pub(crate) fn place_fullscreen(window: HWND) {
    // SAFETY: la ventana es propia y el área sale del monitor principal.
    unsafe {
        let (width, height) = screen_size();
        let _ = SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            0,
            0,
            width,
            height,
            SWP_NOACTIVATE,
        );
    }
}
