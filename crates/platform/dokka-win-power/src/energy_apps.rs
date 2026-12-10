//! Apps visibles que más CPU gastan, como pista de gasto de energía.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use dokka_model::EnergyApp;
use windows::Win32::Foundation::{CloseHandle, FILETIME, TRUE};
use windows::Win32::System::SystemInformation::{GetSystemInfo, SYSTEM_INFO};
use windows::Win32::System::Threading::{
    GetCurrentProcessId, GetProcessTimes, OpenProcess, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};
use windows::core::BOOL;

/// Separación entre las dos medidas de CPU.
const SAMPLE_GAP: Duration = Duration::from_secs(1);
/// Solo se muestran las apps que superan este gasto.
const MIN_CPU_PERCENT: f64 = 8.0;
/// Nunca se muestran más de estas.
const MAX_APPS: usize = 3;

/// Apps con más gasto ahora; vacío si no hay batería o algo falla.
pub(crate) fn read(has_battery: bool) -> Vec<EnergyApp> {
    if !has_battery {
        return Vec::new();
    }
    let cores = processor_count();
    if cores == 0 {
        return Vec::new();
    }
    // SAFETY: no toca memoria, solo pide el id del proceso propio.
    let own = unsafe { GetCurrentProcessId() };
    let first = sample();
    let start = Instant::now();
    std::thread::sleep(SAMPLE_GAP);
    let second = sample();
    let elapsed = start.elapsed().as_secs_f64();
    if elapsed <= 0.0 {
        return Vec::new();
    }
    let first_by_pid: HashMap<u32, (PathBuf, u64)> = first
        .into_iter()
        .map(|(pid, exe, cpu)| (pid, (exe, cpu)))
        .collect();
    let mut by_exe: HashMap<PathBuf, u64> = HashMap::new();
    for (pid, exe, cpu) in second {
        if pid == own {
            // El gasto de Dokka no cuenta.
            continue;
        }
        let Some((first_exe, first_cpu)) = first_by_pid.get(&pid) else {
            continue;
        };
        if *first_exe != exe {
            continue;
        }
        let delta = cpu.saturating_sub(*first_cpu);
        by_exe
            .entry(exe)
            .and_modify(|total| *total = total.saturating_add(delta))
            .or_insert(delta);
    }
    let mut ranked: Vec<(PathBuf, f64)> = by_exe
        .into_iter()
        .map(|(exe, delta)| {
            let percent = delta as f64 / 10_000_000.0 / (elapsed * f64::from(cores)) * 100.0;
            (exe, percent)
        })
        .filter(|(_, percent)| *percent > MIN_CPU_PERCENT)
        .collect();
    ranked.sort_by(|a, b| match b.1.partial_cmp(&a.1) {
        Some(order) => order,
        None => core::cmp::Ordering::Equal,
    });
    ranked
        .into_iter()
        .take(MAX_APPS)
        .map(|(executable, _)| EnergyApp {
            name: display_name(&executable),
            executable,
        })
        .collect()
}

/// Núcleos visibles; 0 si Windows no contesta.
fn processor_count() -> u32 {
    let mut info = SYSTEM_INFO::default();
    // SAFETY: `info` es válido y la API solo lo escribe.
    unsafe { GetSystemInfo(&mut info) };
    info.dwNumberOfProcessors
}

/// Procesos con ventana visible: ruta del .exe y tiempo total de CPU.
fn sample() -> Vec<(u32, PathBuf, u64)> {
    let mut pids = Vec::new();
    // SAFETY: el puntero lleva un `Vec` válido durante la enumeración.
    unsafe {
        let _ = EnumWindows(
            Some(collect_visible),
            windows::Win32::Foundation::LPARAM(&mut pids as *mut _ as isize),
        );
    };
    pids.into_iter()
        .filter_map(|pid| process_cpu_and_path(pid).map(|(exe, cpu)| (pid, exe, cpu)))
        .collect()
}

/// Cada ventana visible de nivel superior aporta su proceso.
unsafe extern "system" fn collect_visible(
    window: windows::Win32::Foundation::HWND,
    state: windows::Win32::Foundation::LPARAM,
) -> BOOL {
    // SAFETY: el llamante garantiza un `Vec<u32>` válido en `state`.
    unsafe {
        if IsWindowVisible(window).as_bool() {
            let mut pid = 0;
            GetWindowThreadProcessId(window, Some(&mut pid as *mut _));
            if pid != 0 {
                let pids = &mut *(state.0 as *mut Vec<u32>);
                if !pids.contains(&pid) {
                    pids.push(pid);
                }
            }
        }
    }
    TRUE
}

/// Ruta y CPU (kernel + usuario) de un proceso; `None` si no deja abrirse.
fn process_cpu_and_path(pid: u32) -> Option<(PathBuf, u64)> {
    // SAFETY: solo pide lectura limitada y el handle se cierra siempre.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let result = (|| {
            let mut kernel = FILETIME::default();
            let mut user = FILETIME::default();
            let mut dummy = FILETIME::default();
            GetProcessTimes(handle, &mut dummy, &mut dummy, &mut kernel, &mut user).ok()?;
            let exe = executable_path(handle)?;
            Some((exe, file_time(kernel).saturating_add(file_time(user))))
        })();
        let _ = CloseHandle(handle);
        result
    }
}

/// Ruta del .exe; `None` si Windows no la da.
fn executable_path(handle: windows::Win32::Foundation::HANDLE) -> Option<PathBuf> {
    let mut buffer = [0u16; 1024];
    let mut length = buffer.len() as u32;
    // SAFETY: el buffer existe y `length` dice su tamaño en caracteres.
    unsafe {
        QueryFullProcessImageNameW(
            handle,
            PROCESS_NAME_WIN32,
            windows::core::PWSTR(buffer.as_mut_ptr()),
            &mut length,
        )
        .ok()?;
    }
    let path = String::from_utf16_lossy(&buffer[..length as usize]);
    if path.is_empty() {
        return None;
    }
    Some(PathBuf::from(path))
}

fn file_time(time: FILETIME) -> u64 {
    (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime)
}

/// Nombre del .exe sin extensión y con la primera letra en mayúscula.
fn display_name(executable: &Path) -> String {
    let stem = executable
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let mut chars = stem.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}
