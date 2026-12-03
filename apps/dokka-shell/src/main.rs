#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! Punto de entrada de Dokka: crea las piezas y las conecta.

mod app_menu_actions;
mod apply_preferences;
mod context_menu;
mod dock_fit;
mod dock_paint;
mod dock_session;
mod dock_tick;
mod floating_panels;
mod frame_stats;
mod frame_stats_events;
mod frame_stats_report;
mod frame_stats_startup;
mod handle_event;
mod handle_frame;
mod launchpad;
mod media;
mod menubar;
mod menubar_actions;
mod menubar_background;
mod menubar_battery;
mod menubar_brightness;
mod menubar_click;
mod menubar_dismiss;
mod menubar_gallery;
mod menubar_language;
mod menubar_music;
mod menubar_network;
mod menubar_search;
mod menubar_toggles;
mod menubar_volume;
mod onboarding;
mod onboarding_pages;
mod perform_click;
mod pinned_apps;
mod preview_actions;
mod preview_large;
mod preview_safety;
mod session_render;
mod settings;
mod settings_keyboard;
mod settings_system;
mod settings_uninstall;
mod settings_window_identity;
mod taskbar_mode;
mod update_window;
mod updates;
mod window_activation;

use std::error::Error;

use dokka_theme::typography;

use dokka_win_apps::explorer_app;
use dokka_win_composition::{SceneRenderer, WindowHandles};
use dokka_win_surface::{Surface, SurfaceOptions};
use dokka_win_tracking::{ChangeWatcher, WINDOWS_CHANGED_MESSAGE};

use crate::dock_session::DockSession;
use crate::handle_event::handle_event;
use crate::pinned_apps::load_pinned;
use crate::taskbar_mode::{hide_taskbar_window, load_taskbar_mode, show_taskbar_window};

fn main() -> Result<(), Box<dyn Error>> {
    // Inicio para el diagnóstico de arranque (solo mide con la variable).
    let boot_start = std::time::Instant::now();
    // Recupera la barra si un cierre anterior la dejó oculta (con su sitio).
    show_taskbar_window();
    // El recorrido va antes de crear nada: así Dokka no sale en su fondo y al
    // cerrarlo arranca con su entrada y lo elegido.
    crate::onboarding::run_onboarding_if_needed();
    // La ventana se crea primero: declara el modo de DPI de todo el proceso.
    let mut surface = Surface::create(SurfaceOptions {
        width: 0.0,
        height: 0.0,
        bottom_margin: 0.0,
        over_taskbar: false,
        position: dokka_model::DockPosition::Bottom,
        hide: 0.0,
    })?;
    surface.settings_place(
        dokka_theme::settings::WIDTH,
        dokka_theme::settings::HEIGHT,
        dokka_theme::settings::SHADOW_MARGIN,
    )?;
    // La ventana blanca se coloca igual que Preferencias; si falla, Dokka sigue.
    if surface
        .update_place(
            dokka_theme::updates::WIDTH,
            dokka_theme::updates::HEIGHT,
            dokka_theme::updates::SHADOW_MARGIN,
        )
        .is_err()
    {
        eprintln!("Dokka no pudo colocar la ventana de actualización");
    }
    // Sin barra superior Dokka sigue funcionando.
    if let Err(error) = crate::menubar::setup_menubar(&mut surface) {
        eprintln!("Dokka no pudo mostrar la barra superior: {error}");
    }
    let renderer = SceneRenderer::attach(
        WindowHandles {
            main: surface.handle(),
            above: surface.above_handle(),
            launchpad: surface.launchpad_handle(),
            preview: surface.preview_handle(),
            settings: surface.settings_handle(),
            menubar: surface.menubar_handle(),
            update: surface.update_handle(),
        },
        surface.scale(),
        surface.settings_scale(),
        surface.update_scale(),
        typography::FONT_FAMILY,
        dokka_icons::LUCIDE_FONT_BYTES,
    )?;
    let explorer = explorer_app();
    let mut session = DockSession::new(renderer, explorer.id.clone());
    // El diagnóstico guarda el inicio real para el arranque y el por segundo.
    session.frame_stats.note_boot(boot_start);
    // El seguimiento incluye SOLO Preferencias del proceso propio, minimizada.
    session.remember_settings_window(surface.settings_handle());
    let _watcher = ChangeWatcher::start();

    load_pinned(&mut session, explorer);
    if load_taskbar_mode(&mut session) {
        // En automático la barra ya empieza oculta (con su sitio liberado).
        hide_taskbar_window();
    }
    crate::apply_preferences::load_preferences(&mut session);
    crate::updates::setup_updates(&mut session);
    session.sync()?;
    session.update_clock_and_trash();
    crate::menubar::refresh_foreground(&mut session);
    crate::menubar::refresh_clock(&mut session);
    session.resize(&mut surface)?;
    crate::session_render::render(&mut session, &mut surface)?;
    // La barra baja desde fuera del borde con Composition; si falla,
    // aparece directamente en su sitio y el resto sigue.
    if let Err(error) = session.renderer.start_menubar_entrance(
        dokka_theme::menubar::HEIGHT,
        dokka_theme::entrance::MENUBAR_DELAY_SECONDS,
        dokka_theme::entrance::MENUBAR_DURATION_SECONDS,
    ) {
        eprintln!("Dokka no pudo animar la entrada de la barra: {error}");
    }

    println!("Dokka en marcha. Para cerrarlo: Ctrl+C en esta terminal.");
    let result = surface.run(WINDOWS_CHANGED_MESSAGE, |surface, event| {
        if let Err(error) = handle_event(&mut session, surface, event) {
            eprintln!("Dokka no pudo atender un evento: {error}");
        }
        session.is_animating()
    });
    // La barra siempre vuelve, también si `run` terminó con error.
    // La ventana de actualización comparte clase e hilo: el WM_QUIT del
    // instalador llega igual a la cola del hilo y Dokka sale por aquí.
    // Salir desde el menú cierra la ventana y también sale por aquí.
    surface.menubar_hide();
    surface.update_hide();
    show_taskbar_window();
    result?;
    Ok(())
}
