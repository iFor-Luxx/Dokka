//! Vtabla de `IAudioPolicyConfigFactory`, ranura por ranura.
//!
//! Windows deja fijar la salida de cada app con la clase de runtime sin
//! documentar `Windows.Media.Internal.AudioPolicyConfig`. Su interfaz no está
//! en el crate `windows` 0.62, así que aquí se declara a mano a partir de dos
//! fuentes independientes que coinciden (código crudo descargado, no
//! adivinado):
//! - EarTrumpet (File-New-Project/EarTrumpet, licencia MIT):
//!   `EarTrumpet/Interop/MMDeviceAPI/IAudioPolicyConfigFactoryVariantFor21H2.cs`
//!   (IID `ab3d4648-e242-459f-b02f-541c70306324`),
//!   `.../IAudioPolicyConfigFactoryVariantForDownlevel.cs`
//!   (IID `2a59116d-6c4f-45e0-a74f-707e3fef9258`),
//!   `EarTrumpet/Interop/Helpers/AudioPolicyConfigFactory*.cs` (elige según
//!   `OSVersions::Version21H2 = 21390`) y
//!   `EarTrumpet/DataModel/WindowsAudio/Internal/AudioPolicyConfigService.cs`
//!   (prefijo/sufijo del id, roles consola+multimedia, `null` para volver a
//!   la predeterminada).
//! - SoundSwitch (Belphemur/SoundSwitch, contraste):
//!   `SoundSwitch.Audio.Manager/Interop/Client/Extended/AudioPolicyConfig.cs`
//!   (ranuras 25/26/27 y los mismos IID) y
//!   `.../Interop/Client/ExtendedPolicyClient.cs` (mismo prefijo/sufijo y
//!   bucle por rol).
//!
//! Aviso MIT: la disposición de la vtabla se aprendió de EarTrumpet (licencia
//! MIT, Copyright (c) Rafael Rivera y colaboradores); la declaración de abajo
//! es propia y no copia su código.
//!
//! Tabla de ranuras (base 0; las dos fuentes coinciden):
//! ```text
//!   0 QueryInterface (IUnknown)
//!   1 AddRef (IUnknown)
//!   2 Release (IUnknown)
//!   3 GetIids (IInspectable: hereda de IInspectable, no de IUnknown)
//!   4 GetRuntimeClassName (IInspectable; se declara, no se llama)
//!   5 GetTrustLevel (IInspectable; se declara, no se llama)
//!   6-24 19 métodos sin documentar (volumen/chat; se declaran, no se llaman)
//!   25 SetPersistedDefaultAudioEndpoint(u32, flujo, rol, HSTRING|null)
//!   26 GetPersistedDefaultAudioEndpoint(u32, flujo, rol, *HSTRING)
//!   27 ClearAllPersistedApplicationDefaultEndpoints (se declara, no se llama)
//! ```
//! El IID `ab3d4648-...` vale desde la compilación 21390 (línea Windows 11) y
//! el `2a59116d-...` en compilaciones anteriores (Windows 10); ambos exponen
//! la misma disposición, así que se prueban los dos con `QueryInterface`
//! en vez de mirar la compilación. El id persistido es
//! `\\?\SWD#MMDEVAPI#` + id de render +
//! `#{e6327cad-dcec-4949-ae8a-991e976a79d2}` (captura:
//! `#{2eef81be-33fa-4800-9670-1cd474972c3f}`).

use std::ffi::c_void;

use windows::core::{GUID, HRESULT};

/// Clase de runtime sin documentar (ambas fuentes usan este nombre).
pub(crate) const CLASS_NAME: &str = "Windows.Media.Internal.AudioPolicyConfig";
/// `IInspectable` para pedir la factoría y descubrir sus IID.
pub(crate) const IID_INSPECTABLE: GUID = GUID {
    data1: 0xaf86e2e0,
    data2: 0xb12d,
    data3: 0x4c6a,
    data4: [0x9c, 0x5a, 0xd7, 0xaa, 0x65, 0x10, 0x1e, 0x90],
};
/// Variante nueva (EarTrumpet `For21H2`, SoundSwitch `H1H2/Win11`).
pub(crate) const IID_21H2: GUID = GUID {
    data1: 0xab3d4648,
    data2: 0xe242,
    data3: 0x459f,
    data4: [0xb0, 0x2f, 0x54, 0x1c, 0x70, 0x30, 0x63, 0x24],
};
/// Variante anterior (EarTrumpet `Downlevel`, SoundSwitch `Pre-H1H2`).
pub(crate) const IID_DOWNLEVEL: GUID = GUID {
    data1: 0x2a59116d,
    data2: 0x6c4f,
    data3: 0x45e0,
    data4: [0xa7, 0x4f, 0x70, 0x7e, 0x3f, 0xef, 0x92, 0x58],
};
/// Prefijo del id persistido (idéntico en ambas fuentes).
pub(crate) const PREFIX: &str = r"\\?\SWD#MMDEVAPI#";
/// Sufijo de render (idéntico en ambas fuentes).
pub(crate) const SUFFIX_RENDER: &str = "#{e6327cad-dcec-4949-ae8a-991e976a79d2}";
/// Sufijo de captura (idéntico en ambas fuentes; aquí solo se lee render).
pub(crate) const SUFFIX_CAPTURE: &str = "#{2eef81be-33fa-4800-9670-1cd474972c3f}";
/// `EDataFlow::eRender = 0` en ambas fuentes (solo se listan salidas).
pub(crate) const FLOW_RENDER: i32 = 0;
/// `ERole::eConsole = 0` en ambas fuentes.
pub(crate) const ROLE_CONSOLE: i32 = 0;
/// `ERole::eMultimedia = 1` en ambas fuentes.
pub(crate) const ROLE_MULTIMEDIA: i32 = 1;

// SAFETY: firmas ABI de `combase.dll` copiadas de la documentación pública;
// solo se llaman con punteros válidos desde bloques con su propio `SAFETY`.
#[link(name = "combase", kind = "raw-dylib")]
unsafe extern "system" {
    pub(crate) fn WindowsCreateString(src: *const u16, len: u32, out: *mut *mut c_void) -> HRESULT;
    pub(crate) fn WindowsDeleteString(handle: *mut c_void) -> HRESULT;
    pub(crate) fn WindowsGetStringRawBuffer(handle: *mut c_void, len: *mut u32) -> *const u16;
    pub(crate) fn RoGetActivationFactory(
        class: *mut c_void,
        iid: *const GUID,
        out: *mut *mut c_void,
    ) -> HRESULT;
}

pub(crate) type QueryInterfaceFn =
    unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT;
pub(crate) type AddRefFn = unsafe extern "system" fn(*mut c_void) -> u32;
pub(crate) type ReleaseFn = unsafe extern "system" fn(*mut c_void) -> u32;
pub(crate) type GetIidsFn =
    unsafe extern "system" fn(*mut c_void, *mut u32, *mut *mut GUID) -> HRESULT;
pub(crate) type SetEndpointFn =
    unsafe extern "system" fn(*mut c_void, u32, i32, i32, *mut c_void) -> HRESULT;
pub(crate) type GetEndpointFn =
    unsafe extern "system" fn(*mut c_void, u32, i32, i32, *mut *mut c_void) -> HRESULT;
pub(crate) type ClearAllFn = unsafe extern "system" fn(*mut c_void) -> HRESULT;

/// Vtabla de `IAudioPolicyConfigFactory` (ver tabla arriba). Los 19
/// intermedios usan los nombres de EarTrumpet; nunca se llaman, solo
/// reservan su sitio para que la 25/26/27 caiga en su lugar.
#[allow(dead_code)]
#[repr(C)]
pub(crate) struct PolicyVtable {
    pub(crate) query_interface: QueryInterfaceFn,      // 0
    pub(crate) add_ref: AddRefFn,                      // 1
    pub(crate) release: ReleaseFn,                     // 2
    pub(crate) get_iids: GetIidsFn,                    // 3
    pub(crate) get_runtime_class_name: *mut c_void,    // 4 (no se llama)
    pub(crate) get_trust_level: *mut c_void,           // 5 (no se llama)
    pub(crate) add_ctx_volume_change: *mut c_void,     // 6 (no se llama)
    pub(crate) remove_ctx_volume_changed: *mut c_void, // 7 (no se llama)
    pub(crate) add_ringer_vibrate_state_changed: *mut c_void, // 8 (no se llama)
    pub(crate) remove_ringer_vibrate_state_changed: *mut c_void, // 9 (no se llama)
    pub(crate) set_volume_group_gain_for_id: *mut c_void, // 10 (no se llama)
    pub(crate) get_volume_group_gain_for_id: *mut c_void, // 11 (no se llama)
    pub(crate) get_active_volume_group_for_endpoint_id: *mut c_void, // 12 (no se llama)
    pub(crate) get_volume_groups_for_endpoint: *mut c_void, // 13 (no se llama)
    pub(crate) get_current_volume_context: *mut c_void, // 14 (no se llama)
    pub(crate) set_volume_group_mute_for_id: *mut c_void, // 15 (no se llama)
    pub(crate) get_volume_group_mute_for_id: *mut c_void, // 16 (no se llama)
    pub(crate) set_ringer_vibrate_state: *mut c_void,  // 17 (no se llama)
    pub(crate) get_ringer_vibrate_state: *mut c_void,  // 18 (no se llama)
    pub(crate) set_preferred_chat_application: *mut c_void, // 19 (no se llama)
    pub(crate) reset_preferred_chat_application: *mut c_void, // 20 (no se llama)
    pub(crate) get_preferred_chat_application: *mut c_void, // 21 (no se llama)
    pub(crate) get_current_chat_applications: *mut c_void, // 22 (no se llama)
    pub(crate) add_chat_context_changed: *mut c_void,  // 23 (no se llama)
    pub(crate) remove_chat_context_changed: *mut c_void, // 24 (no se llama)
    pub(crate) set_persisted_default_audio_endpoint: SetEndpointFn, // 25
    pub(crate) get_persisted_default_audio_endpoint: GetEndpointFn, // 26
    pub(crate) clear_all_persisted_application_default_endpoints: ClearAllFn, // 27 (no se llama)
}
