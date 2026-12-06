//! Centro de control: combina red, volumen, brillo y música con sus botones.

use dokka_components::control_center_panel::{
    ControlCenterHit, ControlCenterProps, control_center_brightness_value, control_center_cell_at,
    control_center_hit, control_center_panel, control_center_size, control_center_slider_value,
    control_center_targets,
};
use dokka_scene::Overlay;

use super::tray::tray_place;
use crate::{Menubar, MenubarAction};

impl Menubar {
    /// Mide con su tamaño real (según ocultos, brillo y modo editar) y lo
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
                control_center_size(
                    self.shown.control_cells,
                    self.shown.hidden_controls,
                    self.brightness,
                    self.control_editing,
                ),
                bar_width,
            ),
        );
        self.control_idle_ticks = 0;
        self.control_cursor_inside = false;
        self.control_motion.snap(control_center_targets(
            self.shown.control_cells,
            self.shown.hidden_controls,
            self.brightness.is_some(),
        ));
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

    /// Recoloca el alto del centro abierto según ocultos, brillo y burbuja.
    pub(crate) fn resize_control_center(&mut self) {
        let size = control_center_size(
            self.shown.control_cells,
            self.shown.hidden_controls,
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
        self.control_motion.retarget(control_center_targets(
            self.shown.control_cells,
            self.shown.hidden_controls,
            self.brightness.is_some(),
        ));
    }

    pub(crate) fn control_props(&self) -> ControlCenterProps {
        ControlCenterProps {
            network: self.network.clone(),
            volume: self.volume,
            now_playing: self.now_playing.clone(),
            artwork: self.artwork(),
            brightness: self.brightness,
            hidden: self.shown.hidden_controls,
            cells: self.shown.control_cells,
            motion: self.control_motion.rects(),
            lifted: self.control_motion.lifted_amount(),
            ghost: self.control_motion.ghost(),
        }
    }

    pub(crate) fn control_overlay(&self) -> Overlay {
        let props = self.control_props();
        let size = control_center_size(
            props.cells,
            props.hidden,
            props.brightness,
            self.control_editing,
        );
        let bounds = self.tray_bounds().unwrap_or(dokka_scene::Rect {
            x: 0.0,
            y: dokka_theme::menubar::HEIGHT,
            width: size.width,
            height: size.height,
        });
        // Sin fundido por fotograma: la salida por piezas la anima
        // Composition con la orden de `dismiss_order`, una sola vez.
        control_center_panel(
            &self.theme,
            &self.control_icons,
            bounds,
            &props,
            self.control_editing,
        )
    }

    /// Botón abajo en un deslizador: fija el nivel ya, como en volumen.
    /// Recuerda cuál se arrastra para que el movimiento siga al mismo.
    /// Al editar guarda la pieza agarrada para reordenar; el "−" lo
    /// resuelve el clic y aquí no hace nada.
    pub(crate) fn control_press(&mut self, x: f32, y: f32) -> Option<MenubarAction> {
        if self.is_control_closing() {
            return None;
        }
        if self.control_editing {
            let bounds = self.tray_bounds()?;
            if let Some(ControlCenterHit::Grab(item)) =
                control_center_hit(bounds, x, y, &self.control_props(), true)
            {
                self.control_motion.grab(
                    item,
                    self.shown.control_cells,
                    (x - bounds.x, y - bounds.y),
                );
            }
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

    /// Arrastrando una pieza en modo editar: su esquina superior izquierda
    /// marca la casilla destino; si cambia, la pieza se coloca allí y las
    /// solapadas se apartan hacia abajo con su resorte, sin guardar aún.
    pub(crate) fn control_reorder(&mut self, x: f32, y: f32) {
        let Some((item, original)) = self.control_motion.grabbed() else {
            return;
        };
        let Some(bounds) = self.tray_bounds() else {
            return;
        };
        self.control_motion
            .cursor_moved((x - bounds.x, y - bounds.y));
        let Some(left_top) = self.control_motion.dragged_left_top() else {
            return;
        };
        let effective = self
            .shown
            .hidden_controls
            .with_brightness_unavailable(self.brightness.is_some());
        let Some((col, row)) = control_center_cell_at(
            self.shown.control_cells,
            self.shown.hidden_controls,
            self.brightness.is_some(),
            item,
            left_top,
        ) else {
            return;
        };
        let current = self
            .shown
            .control_cells
            .resolved(effective, None)
            .cell(item);
        if current.col == col && current.row == row {
            return;
        }
        // Siempre se parte de cómo estaba al agarrar: las vecinas que se
        // apartan vuelven a su sitio si la pieza se aleja, en vez de bajar
        // un poco más cada vez que el cursor pasa por encima.
        let mut next = original;
        next.place(item, col, row, effective);
        self.shown.control_cells = next;
        self.resize_control_center();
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
                let (hidden, cells) = self.hide_control(item);
                Some(MenubarAction::ControlsChanged { hidden, cells })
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
            Some(ControlCenterHit::Grab(_)) => None,
            None => None,
        }
    }
}
