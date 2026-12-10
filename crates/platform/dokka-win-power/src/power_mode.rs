//! Modo de energía con las funciones de esquema de `powrprof.dll`.

use std::sync::Once;

use dokka_model::EnergyMode;
use windows::Win32::Foundation::FreeLibrary;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
use windows::core::{GUID, s, w};

type GetSchemeFn = unsafe extern "system" fn(*mut GUID) -> u32;
type SetSchemeFn = unsafe extern "system" fn(GUID) -> u32;

fn low_power_guid() -> GUID {
    GUID::from_u128(0x961c_c777_2547_4f9d_8174_7d86_181b_8a7a)
}

fn high_power_guid() -> GUID {
    GUID::from_u128(0xded5_74b5_45a0_4f42_8737_4634_5c09_c238)
}

fn guid_of(mode: EnergyMode) -> GUID {
    match mode {
        EnergyMode::Automatic => GUID::zeroed(),
        EnergyMode::LowPower => low_power_guid(),
        EnergyMode::HighPower => high_power_guid(),
    }
}

fn mode_of(guid: &GUID) -> EnergyMode {
    if *guid == low_power_guid() {
        EnergyMode::LowPower
    } else if *guid == high_power_guid() {
        EnergyMode::HighPower
    } else {
        // El cero (automático) y cualquier GUID futuro se muestran igual.
        EnergyMode::Automatic
    }
}

/// Modo actual; `None` si la librería o la función no existen o fallan.
pub(crate) fn mode() -> Option<EnergyMode> {
    static WARN_LIB: Once = Once::new();
    static WARN_FN: Once = Once::new();
    static WARN_CALL: Once = Once::new();
    // SAFETY: la cadena es válida y la librería se libera tras la llamada.
    let library = unsafe { LoadLibraryW(w!("powrprof.dll")) };
    let library = match library {
        Ok(handle) => handle,
        Err(_) => {
            WARN_LIB.call_once(|| eprintln!("Dokka no pudo abrir powrprof.dll"));
            return None;
        }
    };
    // SAFETY: el módulo está cargado y el nombre es válido.
    let proc = unsafe { GetProcAddress(library, s!("PowerGetEffectiveOverlayScheme")) };
    // SAFETY: el módulo está cargado y el nombre es válido.
    let proc =
        proc.or_else(|| unsafe { GetProcAddress(library, s!("PowerGetActualOverlayScheme")) });
    let Some(proc) = proc else {
        // SAFETY: el módulo se abrió en esta función.
        unsafe {
            let _ = FreeLibrary(library);
        };
        WARN_FN.call_once(|| eprintln!("Dokka no encontró lectura del modo de energía"));
        return None;
    };
    // SAFETY: la firma coincide con la pedida y el GUID tiene dueño local.
    let (code, guid) = unsafe {
        let get: GetSchemeFn = core::mem::transmute(proc);
        let mut guid = GUID::zeroed();
        let code = get(&mut guid);
        (code, guid)
    };
    // SAFETY: el módulo se abrió en esta función.
    unsafe {
        let _ = FreeLibrary(library);
    };
    if code != 0 {
        WARN_CALL.call_once(|| eprintln!("Dokka no pudo leer el modo de energía"));
        return None;
    }
    Some(mode_of(&guid))
}

/// Pide a Windows otro modo; si no se puede, no hace nada.
pub(crate) fn set_mode(mode: EnergyMode) {
    static WARN_LIB: Once = Once::new();
    static WARN_FN: Once = Once::new();
    static WARN_CALL: Once = Once::new();
    // SAFETY: la cadena es válida y la librería se libera tras la llamada.
    let library = unsafe { LoadLibraryW(w!("powrprof.dll")) };
    let library = match library {
        Ok(handle) => handle,
        Err(_) => {
            WARN_LIB.call_once(|| eprintln!("Dokka no pudo abrir powrprof.dll"));
            return;
        }
    };
    // SAFETY: el módulo está cargado y el nombre es válido.
    let proc = unsafe { GetProcAddress(library, s!("PowerSetActiveOverlayScheme")) };
    let Some(proc) = proc else {
        // SAFETY: el módulo se abrió en esta función.
        unsafe {
            let _ = FreeLibrary(library);
        };
        WARN_FN.call_once(|| eprintln!("Dokka no encontró cambio del modo de energía"));
        return;
    };
    // SAFETY: la firma coincide con la pedida y el GUID va por valor.
    let code = unsafe {
        let set: SetSchemeFn = core::mem::transmute(proc);
        set(guid_of(mode))
    };
    // SAFETY: el módulo se abrió en esta función.
    unsafe {
        let _ = FreeLibrary(library);
    };
    if code != 0 {
        WARN_CALL.call_once(|| eprintln!("Dokka no pudo cambiar el modo de energía"));
    }
}
