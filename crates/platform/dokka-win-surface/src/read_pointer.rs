use windows::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent, VK_BACK, VK_ESCAPE,
    VK_LEFT, VK_RETURN, VK_RIGHT,
};
use windows::Win32::UI::WindowsAndMessaging::{
    MSG, WM_CHAR, WM_KEYDOWN, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEMOVE, WM_MOUSEWHEEL,
    WM_RBUTTONUP,
};

use crate::SurfaceEvent;

/// `WM_MOUSELEAVE`, que la librería declara junto a controles que no usamos.
const MOUSE_LEFT: u32 = 0x02A3;
/// Bit de `wParam` que indica la tecla Mayús pulsada.
const SHIFT_HELD: usize = 0x0004;

/// Traduce mensajes del mouse y del teclado. `is_pressed` recuerda que el botón bajó aquí.
/// Las teclas de escritura llegan por `WM_CHAR`, que Windows genera al traducir
/// `WM_KEYDOWN`; las de control se leen de `WM_KEYDOWN` y la rueda de `WM_MOUSEWHEEL`.
pub(crate) fn read_pointer(
    message: &MSG,
    scale: f32,
    is_pressed: &mut bool,
) -> Option<SurfaceEvent> {
    match message.message {
        WM_KEYDOWN if message.wParam.0 == VK_ESCAPE.0 as usize => Some(SurfaceEvent::Dismissed),
        WM_KEYDOWN if message.wParam.0 == VK_RETURN.0 as usize => {
            Some(SurfaceEvent::LaunchpadEnter)
        }
        WM_KEYDOWN if message.wParam.0 == VK_BACK.0 as usize => {
            Some(SurfaceEvent::LaunchpadBackspace)
        }
        WM_KEYDOWN if message.wParam.0 == VK_LEFT.0 as usize => {
            Some(SurfaceEvent::LaunchpadPrevPage)
        }
        WM_KEYDOWN if message.wParam.0 == VK_RIGHT.0 as usize => {
            Some(SurfaceEvent::LaunchpadNextPage)
        }
        WM_CHAR => typed_character(message),
        WM_MOUSEWHEEL => Some(SurfaceEvent::LaunchpadWheel {
            delta: wheel_delta(message),
        }),
        WM_MOUSEMOVE => {
            let (x, y) = pointer_position(message, scale);
            let mut request = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: message.hwnd,
                dwHoverTime: 0,
            };
            // SAFETY: `request` está completa; pide el aviso de salida del cursor.
            let _ = unsafe { TrackMouseEvent(&mut request) };
            Some(SurfaceEvent::PointerMoved { x, y })
        }
        MOUSE_LEFT => {
            *is_pressed = false;
            Some(SurfaceEvent::PointerLeft)
        }
        WM_LBUTTONDOWN => {
            *is_pressed = true;
            None
        }
        WM_LBUTTONUP if std::mem::take(is_pressed) => {
            let (x, y) = pointer_position(message, scale);
            Some(SurfaceEvent::Clicked {
                x,
                y,
                with_shift: message.wParam.0 & SHIFT_HELD != 0,
            })
        }
        WM_RBUTTONUP => {
            let (x, y) = pointer_position(message, scale);
            Some(SurfaceEvent::RightClicked { x, y })
        }
        _ => None,
    }
}

/// Letra de `WM_CHAR`; los controles se ignoran.
fn typed_character(message: &MSG) -> Option<SurfaceEvent> {
    let character = char::from_u32(message.wParam.0 as u32)?;
    if character.is_control() {
        return None;
    }
    Some(SurfaceEvent::LaunchpadTyped { character })
}

/// Traduce los mensajes de la ventana de Preferencias. Como el dock, pero con
/// aviso de botón abajo para arrastrar la ventana desde su franja superior;
/// el botón derecho no hace nada. Las teclas llegan como en el Launchpad
/// (`WM_CHAR` con `TranslateMessage`), pero con eventos propios para no
/// mezclarse con él.
/// Mientras el botón está abajo usa `SetCapture` para que el movimiento y la
/// suelta lleguen aunque el cursor salga (como la barra): así arrastrar un
/// deslizador sigue funcionando fuera y soltar fuera no dispara otra cosa.
pub(crate) fn read_settings_pointer(
    message: &MSG,
    scale: f32,
    is_pressed: &mut bool,
) -> Option<SurfaceEvent> {
    match message.message {
        WM_KEYDOWN if message.wParam.0 == VK_ESCAPE.0 as usize => {
            Some(SurfaceEvent::SettingsEscape)
        }
        WM_KEYDOWN if message.wParam.0 == VK_RETURN.0 as usize => Some(SurfaceEvent::SettingsEnter),
        WM_KEYDOWN if message.wParam.0 == VK_BACK.0 as usize => {
            Some(SurfaceEvent::SettingsBackspace)
        }
        WM_CHAR => typed_settings_character(message),
        WM_MOUSEWHEEL => Some(SurfaceEvent::SettingsWheel {
            delta: wheel_delta(message),
        }),
        WM_MOUSEMOVE => {
            let (x, y) = pointer_position(message, scale);
            let mut request = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: message.hwnd,
                dwHoverTime: 0,
            };
            // SAFETY: `request` está completa; pide el aviso de salida del cursor.
            let _ = unsafe { TrackMouseEvent(&mut request) };
            Some(SurfaceEvent::SettingsMoved { x, y })
        }
        MOUSE_LEFT => {
            if *is_pressed {
                // Con captura el movimiento sigue llegando fuera; no se pierde
                // el arrastre ni se apaga el hover a medias.
                return None;
            }
            Some(SurfaceEvent::SettingsLeft)
        }
        WM_LBUTTONDOWN => {
            *is_pressed = true;
            // SAFETY: la ventana recibe el mensaje y sigue viva; captura el ratón.
            unsafe {
                SetCapture(message.hwnd);
            }
            let (x, y) = pointer_position(message, scale);
            Some(SurfaceEvent::SettingsPressed { x, y })
        }
        WM_LBUTTONUP => {
            let was_pressed = std::mem::take(is_pressed);
            // SAFETY: libera la captura tomada al pulsar; sin captura es inofensivo.
            unsafe {
                let _ = ReleaseCapture();
            }
            if !was_pressed {
                return None;
            }
            let (x, y) = pointer_position(message, scale);
            Some(SurfaceEvent::SettingsClicked { x, y })
        }
        _ => None,
    }
}

/// Letra de `WM_CHAR` para Preferencias; los controles se ignoran.
fn typed_settings_character(message: &MSG) -> Option<SurfaceEvent> {
    let character = char::from_u32(message.wParam.0 as u32)?;
    if character.is_control() {
        return None;
    }
    Some(SurfaceEvent::SettingsTyped { character })
}

/// Traduce los mensajes de la ventana de actualización. Como Preferencias:
/// aviso de botón abajo para arrastrar desde su franja superior y captura
/// del ratón para no perder el arrastre fuera. Sin teclado salvo Esc.
pub(crate) fn read_update_pointer(
    message: &MSG,
    scale: f32,
    is_pressed: &mut bool,
) -> Option<SurfaceEvent> {
    match message.message {
        WM_KEYDOWN if message.wParam.0 == VK_ESCAPE.0 as usize => Some(SurfaceEvent::UpdateEscape),
        WM_MOUSEWHEEL => Some(SurfaceEvent::UpdateWheel {
            delta: wheel_delta(message),
        }),
        WM_MOUSEMOVE => {
            let (x, y) = pointer_position(message, scale);
            let mut request = TRACKMOUSEEVENT {
                cbSize: size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: message.hwnd,
                dwHoverTime: 0,
            };
            // SAFETY: `request` está completa; pide el aviso de salida del cursor.
            let _ = unsafe { TrackMouseEvent(&mut request) };
            Some(SurfaceEvent::UpdateMoved { x, y })
        }
        MOUSE_LEFT => {
            if *is_pressed {
                return None;
            }
            Some(SurfaceEvent::UpdateLeft)
        }
        WM_LBUTTONDOWN => {
            *is_pressed = true;
            // SAFETY: la ventana recibe el mensaje y sigue viva; captura el ratón.
            unsafe {
                SetCapture(message.hwnd);
            }
            let (x, y) = pointer_position(message, scale);
            Some(SurfaceEvent::UpdatePressed { x, y })
        }
        WM_LBUTTONUP => {
            let was_pressed = std::mem::take(is_pressed);
            // SAFETY: libera la captura tomada al pulsar; sin captura es inofensivo.
            unsafe {
                let _ = ReleaseCapture();
            }
            if !was_pressed {
                return None;
            }
            let (x, y) = pointer_position(message, scale);
            Some(SurfaceEvent::UpdateClicked { x, y })
        }
        _ => None,
    }
}

/// Desplazamiento de la rueda, en unidades de Windows (120 por paso).
pub(crate) fn wheel_delta(message: &MSG) -> i16 {
    (message.wParam.0 >> 16) as i16
}

/// Las coordenadas llegan como dos enteros de 16 bits con signo, en píxeles.
pub(crate) fn pointer_position(message: &MSG, scale: f32) -> (f32, f32) {
    let x = f32::from(message.lParam.0 as i16) / scale;
    let y = f32::from((message.lParam.0 >> 16) as i16) / scale;
    (x, y)
}
