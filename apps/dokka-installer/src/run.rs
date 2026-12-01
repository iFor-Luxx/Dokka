//! Bucle de la ventana: dibuja la isla y atiende sus acciones.
//!
//! Crea la ventana centrada, le pone la foto de fondo y repinta la escena
//! solo si cambió lo dibujado. El trabajo corre en `worker` y su avance
//! llega como `Refresh`.

use std::error::Error;
use std::sync::mpsc::{Receiver, Sender, channel};

use dokka_setup::{Setup, SetupAction};
use dokka_theme::{installer as measures, typography};
use dokka_win_composition::{InstallerEntryData, InstallerPhoto, InstallerRenderer};
use dokka_win_surface::{InstallerEvent, InstallerWindow};

use crate::entry::{entry_blocked, retire_entry_if_done};
use crate::update_mode::{relaunch_after_failed_update, update_finished};
use crate::work::{launch_work, start_work};
use crate::worker::WorkerMsg;

/// Aviso propio para recoger el canal del hilo de trabajo.
pub(crate) const WAKE_MESSAGE: u32 = 0x8101;

/// Foto de fondo embebida en el binario.
static BEACH: &[u8] = include_bytes!("../../../assets/installer/playa.jpg");
/// Cielo, mar y arena sin montañas: base de la entrada.
static FONDO: &[u8] = include_bytes!("../../../assets/installer/fondo.jpg");
/// Montaña izquierda con transparencia real.
static IZQUIERDA: &[u8] = include_bytes!("../../../assets/installer/izquierda.png");
/// Montaña derecha con transparencia real.
static DERECHA: &[u8] = include_bytes!("../../../assets/installer/derecha.png");

/// Todo lo que la ventana necesita para atender un evento.
pub(crate) struct Ui {
    pub(crate) renderer: InstallerRenderer,
    theme: dokka_theme::Theme,
    pub(crate) setup: Setup,
    pub(crate) painted: Option<dokka_setup::PaintedSetup>,
    pub(crate) sender: Sender<WorkerMsg>,
    receiver: Receiver<WorkerMsg>,
    pub(crate) entry_start: std::time::Instant,
    /// Cuándo terminó la actualización, para cerrar sola tras un momento.
    pub(crate) update_done_at: Option<std::time::Instant>,
}

/// Arranca la ventana y la atiende hasta que se cierre.
pub(crate) fn run() -> Result<(), Box<dyn Error>> {
    // `--uninstall` manda si viene junto a `--update`: borrar es lo explícito.
    let uninstall = std::env::args().any(|arg| arg == "--uninstall");
    let update = !uninstall && std::env::args().any(|arg| arg == "--update");
    let mut window = InstallerWindow::create()?;
    window.place(measures::WIDTH, measures::HEIGHT, measures::SHADOW_MARGIN)?;
    let theme = dokka_theme::light();
    let photo = InstallerPhoto {
        bytes: BEACH,
        fallback: theme.installer.fallback,
        width: measures::WIDTH,
        height: measures::HEIGHT,
        margin: measures::SHADOW_MARGIN,
        radius: measures::CORNER_RADIUS,
    };
    let entry = InstallerEntryData {
        fondo: FONDO,
        izquierda: IZQUIERDA,
        derecha: DERECHA,
        travel: measures::ENTRY_TRAVEL,
        blur_max: measures::ENTRY_BLUR_MAX,
        mountains_seconds: measures::ENTRY_MOUNTAINS_SECONDS,
        photo_fade_seconds: measures::ENTRY_PHOTO_FADE_SECONDS,
        content_delay_seconds: measures::ENTRY_CONTENT_DELAY_SECONDS,
        content_seconds: measures::ENTRY_CONTENT_SECONDS,
        rise: measures::ENTRY_CONTENT_RISE,
        ease_x1: measures::ENTRY_EASE_X1,
        ease_y1: measures::ENTRY_EASE_Y1,
        ease_x2: measures::ENTRY_EASE_X2,
        ease_y2: measures::ENTRY_EASE_Y2,
    };
    let renderer = InstallerRenderer::attach(
        window.raw(),
        window.scale(),
        typography::FONT_FAMILY,
        dokka_icons::LUCIDE_FONT_BYTES,
        &photo,
        &entry,
    )?;
    let (sender, receiver) = channel::<WorkerMsg>();
    let setup = if update {
        let previous = dokka_win_install::previous_install_options();
        Setup::new_update(previous.start_with_windows, previous.desktop_shortcut)
    } else {
        Setup::new(uninstall)
    };
    let mut ui = Ui {
        renderer,
        theme,
        setup,
        painted: None,
        sender,
        receiver,
        entry_start: std::time::Instant::now(),
        update_done_at: None,
    };
    draw(&mut ui);
    window.show()?;
    if update {
        // Sin bienvenida ni opciones: instala solo desde el arranque.
        launch_work(&mut window, &mut ui);
    }
    let result = window.run(WAKE_MESSAGE, |window, event| handle(window, event, &mut ui));
    result?;
    Ok(())
}

/// Dibuja si cambió lo dibujado.
pub(crate) fn draw(ui: &mut Ui) {
    let painted = ui.setup.painted();
    if ui.painted.as_ref() == Some(&painted) {
        return;
    }
    ui.painted = Some(painted);
    if ui
        .renderer
        .draw(&dokka_setup::setup_scene(&ui.theme, &mut ui.setup))
        .is_err()
    {
        ui.painted = None;
    }
}

/// Atiende un evento; devuelve si quiere seguir recibiendo fotogramas.
fn handle(window: &mut InstallerWindow, event: InstallerEvent, ui: &mut Ui) -> bool {
    match event {
        InstallerEvent::PointerMoved { x, y } => {
            retire_entry_if_done(ui);
            if entry_blocked(ui) {
                return false;
            }
            ui.setup.pointer_moved(x, y);
            draw(ui);
        }
        InstallerEvent::PointerLeft => {
            retire_entry_if_done(ui);
            if entry_blocked(ui) {
                return false;
            }
            ui.setup.pointer_left();
            draw(ui);
        }
        InstallerEvent::Pressed { x, y } => {
            retire_entry_if_done(ui);
            if entry_blocked(ui) {
                return false;
            }
            ui.setup.press(x, y);
            if ui.setup.drag_zone(x, y) {
                window.begin_drag();
            }
            draw(ui);
        }
        InstallerEvent::Clicked { x, y } => {
            retire_entry_if_done(ui);
            if entry_blocked(ui) {
                return false;
            }
            let action = ui.setup.release(x, y);
            draw(ui);
            act(window, action, ui);
        }
        InstallerEvent::Dismissed => {
            if !ui.setup.is_working() {
                if ui.setup.screen() == dokka_setup::Screen::UpdateError {
                    // El rollback ya devolvió los archivos: reabre el Dokka que estaba.
                    relaunch_after_failed_update();
                }
                window.close();
            } else if window.show().is_err() {
                // Windows ya la ocultó (Alt+F4): sin poder volver, sigue el trabajo.
                eprintln!("El instalador no pudo volver a mostrarse");
            }
        }
        // El segundo a segundo recupera avisos perdidos durante un arrastre.
        InstallerEvent::Tick | InstallerEvent::Refresh => {
            retire_entry_if_done(ui);
            while let Ok(message) = ui.receiver.try_recv() {
                match message {
                    WorkerMsg::Progress { step, fraction } => {
                        ui.setup.set_progress(step, fraction);
                    }
                    WorkerMsg::Done { detail } => {
                        if let Some(detail) = detail {
                            let title = if ui.setup.is_uninstall() {
                                "No se pudo desinstalar"
                            } else if ui.setup.is_update() {
                                "No se pudo actualizar"
                            } else {
                                "No se pudo instalar"
                            };
                            ui.setup.fail(title, &detail);
                        } else {
                            ui.setup.finish();
                            if ui.setup.is_update() {
                                // Al terminar bien abre Dokka y se cierra solo tras un momento.
                                use dokka_contracts::Installer;
                                let installer =
                                    dokka_win_install::WindowsInstaller::new(crate::PAYLOAD);
                                let _ = installer.launch_dokka();
                                ui.update_done_at = Some(std::time::Instant::now());
                            }
                        }
                    }
                }
            }
            draw(ui);
            if update_finished(ui) {
                window.close();
            }
        }
        InstallerEvent::Frame { seconds } => {
            if ui.setup.advance(seconds) {
                draw(ui);
                return true;
            }
        }
    }
    ui.setup.fade() < 1.0
}

/// Ejecuta la acción que pide la isla.
fn act(window: &mut InstallerWindow, action: Option<SetupAction>, ui: &mut Ui) {
    match action {
        None => {}
        Some(SetupAction::Close) => {
            if !ui.setup.is_working() {
                if ui.setup.screen() == dokka_setup::Screen::UpdateError {
                    // El rollback ya devolvió los archivos: reabre el Dokka que estaba.
                    relaunch_after_failed_update();
                }
                window.close();
            }
        }
        Some(SetupAction::ShowOptions) => {
            ui.setup.show_options();
            draw(ui);
        }
        Some(SetupAction::BackWelcome) => {
            ui.setup.back_welcome();
            draw(ui);
        }
        Some(SetupAction::ToggleStart) => {
            ui.setup.toggle_start();
            draw(ui);
        }
        Some(SetupAction::ToggleShortcut) => {
            ui.setup.toggle_shortcut();
            draw(ui);
        }
        Some(SetupAction::OptionsDone) => {
            ui.setup.options_done();
            draw(ui);
        }
        Some(SetupAction::StartInstall) => start_work(window, ui, false),
        Some(SetupAction::StartUninstall) => start_work(window, ui, true),
        Some(SetupAction::ToggleRemove) => {
            ui.setup.toggle_remove();
            draw(ui);
        }
        Some(SetupAction::Retry) => {
            ui.setup.retry();
            draw(ui);
            launch_work(window, ui);
        }
        Some(SetupAction::Launch) => {
            use dokka_contracts::Installer;
            let installer = dokka_win_install::WindowsInstaller::new(crate::PAYLOAD);
            let _ = installer.launch_dokka();
            window.close();
        }
    }
}
