//! Centro de control: combina red, volumen, brillo y música con sus botones.

use dokka_components::control_center_panel::{
    ControlCenterHit, ControlCenterProps, control_center_brightness_value, control_center_hit,
    control_center_panel, control_center_size, control_center_slider_value,
};
use dokka_model::{SystemToggle, SystemToggleStates};
use dokka_scene::Overlay;

use super::tray::tray_place;
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// Mide con su tamaño real (según arreglo, brillo y modo editar) y lo
    /// coloca bajo su icono. Reutiliza los datos de volumen, brillo, red y
    /// música ya guardados. Al abrir nunca empieza editando y empieza la
    /// cuenta de inactividad: el clic cayó en el icono, fuera del panel.
    pub fn open_control_center(&mut self, bar_width: f32) {
        let Some(anchor) = self.tray_anchor(super::TrayKind::ControlCenter, bar_width) else {
            return;
        };
        self.control_editing = false;
        self.show_tray(
            super::TrayKind::ControlCenter,
            tray_place(
                anchor,
                control_center_size(&self.shown.controls, self.brightness, self.control_editing),
                bar_width,
            ),
        );
        self.control_idle_ticks = 0;
        self.control_cursor_inside = false;
    }

    /// Último estado conocido de los 6 interruptores; lo pone el shell cada
    /// poco con el centro abierto. No recoloca nada: el tamaño del panel no
    /// depende de ellos. Solo cambia si es distinto, para no repintar de más.
    pub fn set_system_toggles(&mut self, states: SystemToggleStates) {
        if self.toggles != states {
            self.toggles = states;
        }
    }

    /// Brillo DDC de 0 a 1 (`None` sin DDC); recoloca el alto si el centro
    /// está abierto, como las salidas de audio en el volumen.
    pub fn set_brightness(&mut self, brightness: Option<f32>) {
        let changed = self.brightness != brightness;
        self.brightness = brightness;
        if changed && self.tray_kind() == Some(super::TrayKind::ControlCenter) {
            self.resize_control_center();
        }
    }

    /// Acomodo con el que se mide el alto: en vuelo, el que quedaría al soltar
    /// (si no, el hueco de abajo saldría cortado por el borde del panel).
    fn arrangement_for_size(&self) -> dokka_model::ControlArrangement {
        let mut arrangement = self.shown.controls;
        let (Some(drag), Some(bounds)) = (self.control_drag, self.tray_bounds()) else {
            return arrangement;
        };
        let target = dokka_components::control_center_panel::drop_target(
            bounds,
            &arrangement,
            self.brightness.is_some(),
            drag.item,
            drag.x,
            drag.y,
        );
        if arrangement.is_hidden(drag.item) {
            arrangement.show_at_end(drag.item);
        }
        arrangement.move_before(drag.item, target);
        arrangement
    }

    /// Recoloca el alto del centro abierto según arreglo, brillo y burbuja.
    pub(crate) fn resize_control_center(&mut self) {
        let size = control_center_size(
            &self.arrangement_for_size(),
            self.brightness,
            self.control_editing,
        );
        self.tray = self.tray.map(|open| super::OpenTray {
            panel: dokka_scene::Rect {
                x: open.panel.x,
                y: open.panel.y,
                width: size.width,
                height: size.height,
            },
            ..open
        });
    }

    pub(crate) fn control_props(&self) -> ControlCenterProps {
        ControlCenterProps {
            network: self.network.clone(),
            volume: self.volume,
            now_playing: self.now_playing.clone(),
            artwork: self.artwork(),
            brightness: self.brightness,
            // Estado real de los 6 interruptores (`None`: no disponible).
            toggles: self.toggles,
            arrangement: self.shown.controls,
            // En vuelo el panel se dibuja con hueco y pieza levantada.
            drag: self.control_drag,
            // Cada pieza se dibuja donde la lleva el movimiento.
            motion: self.control_motion_rects(),
        }
    }

    pub(crate) fn control_overlay(&self) -> Overlay {
        let props = self.control_props();
        let size = control_center_size(&props.arrangement, props.brightness, self.control_editing);
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: dokka_theme::menubar::HEIGHT,
            width: size.width,
            height: size.height,
        });
        // Sin fundido por fotograma: la salida por piezas la anima
        // Composition con la orden de `dismiss_order`, una sola vez.
        let mut overlay = control_center_panel(
            &self.theme,
            &self.control_icons,
            bounds,
            &props,
            self.control_editing,
        );
        // El menú de pieza va fundido encima (la escena no tiene una capa más).
        self.control_menu_overlay_into(&mut overlay);
        overlay
    }

    /// Botón abajo en un deslizador: fija el nivel ya, como en volumen.
    /// Recuerda cuál se arrastra para que el movimiento siga al mismo.
    /// Al editar, con el menú de pieza o cerrándose no hay arrastre.
    pub(crate) fn control_press(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        if self.control_editing || self.control_menu.is_some() || self.is_control_closing() {
            return None;
        }
        let bounds = self.tray_bounds()?;
        match control_center_hit(bounds, x, y, &self.control_props(), self.control_editing) {
            Some(ControlCenterHit::Slider(level)) => {
                self.dragging_slider = true;
                self.dragging_brightness = false;
                Some(MenubarAction::VolumeSetLevel(level))
            }
            Some(ControlCenterHit::Brightness(level)) => {
                self.dragging_slider = true;
                self.dragging_brightness = true;
                Some(MenubarAction::BrightnessSetLevel(level))
            }
            _ => None,
        }
    }

    /// Arrastrando desde el centro: el nivel sigue al cursor en su tarjeta.
    /// Al editar no hay arrastre.
    pub(crate) fn control_drag(&mut self, x: f32) -> Option<MenubarAction> {
        if !self.dragging_slider || self.control_editing {
            return None;
        }
        let bounds = self.tray_bounds()?;
        let props = self.control_props();
        if self.dragging_brightness {
            Some(MenubarAction::BrightnessSetLevel(
                control_center_brightness_value(bounds, x, &props),
            ))
        } else {
            Some(MenubarAction::VolumeSetLevel(control_center_slider_value(
                bounds, x, &props,
            )))
        }
    }

    /// El resto delega en las variantes de cada panel; la tarjeta de red
    /// abre el panel de red sin pasar por el shell. Los círculos nuevos
    /// devuelven su acción para que el shell los abra con el lanzador.
    /// La burbuja entra en modo editar; un "−" oculta ese control al momento
    /// y pide guardarlo. Al editar, lo demás no hace su acción.
    pub(crate) fn control_click(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
    ) -> Option<MenubarAction> {
        let bounds = self.tray_bounds()?;
        let hit = control_center_hit(bounds, x, y, &self.control_props(), self.control_editing);
        match hit {
            Some(ControlCenterHit::Remove(item)) => {
                let arrangement = self.hide_control(item);
                Some(MenubarAction::ControlsChanged(arrangement))
            }
            Some(ControlCenterHit::Edit) => {
                self.enter_control_edit();
                None
            }
            Some(ControlCenterHit::Slider(level)) => Some(MenubarAction::VolumeSetLevel(level)),
            Some(ControlCenterHit::Brightness(level)) => {
                Some(MenubarAction::BrightnessSetLevel(level))
            }
            Some(ControlCenterHit::Mute) => Some(MenubarAction::VolumeToggleMute),
            Some(ControlCenterHit::Previous) => Some(MenubarAction::MusicPrevious),
            Some(ControlCenterHit::Toggle) => Some(MenubarAction::MusicToggle),
            Some(ControlCenterHit::Next) => Some(MenubarAction::MusicNext),
            // Interruptor del sistema (variante con dato; la de música de
            // arriba es la unitaria): sin estado no hace nada; si no, pide
            // ponerlo al contrario y adelanta el estado hasta la lectura real.
            Some(ControlCenterHit::Toggle(toggle)) => self.press_system_toggle(toggle),
            Some(ControlCenterHit::Preferences) => Some(MenubarAction::OpenSettings),
            Some(ControlCenterHit::Desktop) => Some(MenubarAction::ShowDesktop),
            Some(ControlCenterHit::Lock) => Some(MenubarAction::LockScreen),
            Some(ControlCenterHit::TaskView) => Some(MenubarAction::TaskView),
            Some(ControlCenterHit::Project) => Some(MenubarAction::Project),
            Some(ControlCenterHit::Calculator) => Some(MenubarAction::Calculator),
            Some(ControlCenterHit::ScreenClip) => Some(MenubarAction::ScreenClip),
            Some(ControlCenterHit::Clock) => Some(MenubarAction::Clock),
            Some(ControlCenterHit::TaskManager) => Some(MenubarAction::TaskManager),
            Some(ControlCenterHit::Network) => {
                self.open_network(bar_width);
                None
            }
            None => None,
        }
    }

    /// Clic en un interruptor del sistema sin editar: `None` no disponible y
    /// no hace nada; si no, emite ponerlo al contrario y adelanta el estado
    /// (optimista) hasta que llegue la lectura real del shell.
    fn press_system_toggle(&mut self, toggle: SystemToggle) -> Option<MenubarAction> {
        if self.control_editing || self.control_menu.is_some() || self.is_control_closing() {
            return None;
        }
        let current = self.toggles.get(toggle)?;
        let next = !current;
        self.toggles.set(toggle, Some(next));
        Some(MenubarAction::ToggleSystem(toggle, next))
    }
}
