//! Fotogramas del volumen: tiradores, interruptor, despliegue y menú.
//!
//! El shell avanza un paso por fotograma y repinta mientras algo cambie.

use crate::Menubar;

/// Velocidad del despliegue de "Opciones avanzadas", de 0 a 1 por segundo.
const MIXER_SPEED: f32 = 4.0;

impl Menubar {
    /// Avanza un paso; `true` si hay que repintar.
    pub fn tick_volume(&mut self, seconds: f32) -> bool {
        let seconds = seconds.clamp(0.0, 0.05);
        let swell = self.volume_swell.tick(seconds);
        let mute = self.volume_mute.tick(seconds);
        let target = if self.volume_mixer_target { 1.0 } else { 0.0 };
        let before = self.volume_mixer_open;
        let next = if (target - before).abs() <= MIXER_SPEED * seconds {
            target
        } else if target > before {
            before + MIXER_SPEED * seconds
        } else {
            before - MIXER_SPEED * seconds
        };
        self.volume_mixer_open = next;
        let mixer = before != next;
        if mixer && self.tray_kind() == Some(super::TrayKind::Volume) {
            self.resize_volume();
        }
        let menu = self.tick_volume_menu(seconds);
        swell || mute || mixer || menu
    }

    /// `true` mientras algún tirador, el interruptor, el despliegue o el
    /// menú se mueven: el shell pide fotogramas. Recién pulsado, la lente aún
    /// mide cero: cuenta ya que le falta crecer, o nunca arrancaría.
    pub fn is_volume_animating(&self) -> bool {
        let swell_target = f32::from(u8::from(self.volume_swell.is_pressed()));
        if self.volume_swell.lift() != swell_target {
            return true;
        }
        let mute = &self.volume_mute;
        let mute_moving = if mute.is_pressed() {
            mute.lift() < 1.0
        } else {
            let target = f32::from(u8::from(mute.is_on()));
            (mute.position() - target).abs() > 0.004 || mute.lift() > 0.0
        };
        if mute_moving {
            return true;
        }
        if (self.volume_mixer_open - f32::from(u8::from(self.volume_mixer_target))).abs() > 0.001 {
            return true;
        }
        self.volume_menu
            .as_ref()
            .is_some_and(|menu| !menu.drop.is_settled())
    }

    /// Alto extra de ventana si el mezclador desplegado llega más abajo que
    /// la ventana normal. `None` si cabe o no está abierto.
    pub fn volume_window_height(&self, screen_height: f32) -> Option<f32> {
        if self.tray_kind() != Some(super::TrayKind::Volume) {
            return None;
        }
        let panel = self.tray_bounds()?;
        let needed =
            panel.y + panel.height + dokka_theme::menubar::PANEL_SHADOW_ROOM + menu_room(self);
        if needed <= dokka_theme::menubar::WINDOW_HEIGHT {
            return None;
        }
        if screen_height.is_nan() || screen_height <= 0.0 {
            return Some(needed);
        }
        Some(needed.min(screen_height))
    }
}

/// Aire bajo el panel si el menú de salidas cuelga fuera de él.
fn menu_room(menubar: &Menubar) -> f32 {
    let Some(menu) = menubar.volume_menu.as_ref() else {
        return 0.0;
    };
    if !menu.drop.is_open() {
        return 0.0;
    }
    let screen = dokka_scene::Rect {
        x: 0.0,
        y: 0.0,
        width: 10_000.0,
        height: 10_000.0,
    };
    let Some(bounds) = menubar.volume_menu_bounds(screen) else {
        return 0.0;
    };
    let panel = menubar
        .tray_bounds()
        .map_or(0.0, |panel| panel.y + panel.height);
    (bounds.y + bounds.height - panel).max(0.0)
}
