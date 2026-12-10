//! Gotas "Liquid Glass" de las 11 piezas del Centro de control.
//!
//! El estado vive en `ControlMotion` (sin tocar `state.rs`): una gota por
//! pieza, la pieza pulsada y un aviso de entrada recién llegada. La isla
//! avisa de hover/pulsación/arrastre/suelta y avanza los resortes por
//! fotograma; el componente dibuja con `flex`, `corner_radius`, `scale` y
//! `glow`. Sin editar ni galería no hay gotas.

use dokka_components::control_center_panel::{
    control_center_circle_slot, control_center_liquid_at,
};
use dokka_components::slider::Swell;
use dokka_liquid_glass::LiquidMotion;
use dokka_model::ControlItem;

use super::TrayKind;
use super::control_motion::ControlMotion;
use crate::{Menubar, MenubarAction};

/// Las 11 piezas con gota, en orden de fábrica: todo menos deslizadores.
pub(crate) const LIQUID_CIRCLES: [ControlItem; 11] = [
    ControlItem::Network,
    ControlItem::Music,
    ControlItem::Desktop,
    ControlItem::Lock,
    ControlItem::Settings,
    ControlItem::TaskView,
    ControlItem::Project,
    ControlItem::Calculator,
    ControlItem::ScreenClip,
    ControlItem::Clock,
    ControlItem::TaskManager,
];

/// Acción de hoy para cada pieza con clic simple, sin pasar por el golpe.
fn circle_action(
    item: ControlItem,
    bar_width: f32,
    menubar: &mut Menubar,
) -> Option<MenubarAction> {
    match item {
        ControlItem::Desktop => Some(MenubarAction::ShowDesktop),
        ControlItem::Lock => Some(MenubarAction::LockScreen),
        ControlItem::TaskView => Some(MenubarAction::TaskView),
        ControlItem::Project => Some(MenubarAction::Project),
        ControlItem::Calculator => Some(MenubarAction::Calculator),
        ControlItem::ScreenClip => Some(MenubarAction::ScreenClip),
        ControlItem::Clock => Some(MenubarAction::Clock),
        ControlItem::TaskManager => Some(MenubarAction::TaskManager),
        ControlItem::Settings => Some(MenubarAction::OpenSettings),
        ControlItem::Network => {
            menubar.open_network(bar_width);
            None
        }
        _ => None,
    }
}

impl ControlMotion {
    /// Marca el hover: solo esta pieza con luz, el resto sin ella. Si hay
    /// una pulsada, la arrastra como goma. Pide un fotograma si algo cambió.
    pub(crate) fn liquid_hover(&mut self, hovered: Option<ControlItem>) {
        if self.liquid_hovered == hovered && self.liquid_pressed.is_none() {
            return;
        }
        self.liquid_hovered = hovered;
        for piece in LIQUID_CIRCLES {
            self.liquid[piece as usize].hover(Some(piece) == hovered);
        }
        self.liquid_kick = true;
        self.serial = self.serial.wrapping_add(1);
    }

    /// Botón abajo sobre esta pieza: la arma para la suelta.
    pub(crate) fn liquid_press(&mut self, item: ControlItem, x: f32, y: f32) {
        let slot = item as usize;
        self.liquid_hovered = Some(item);
        self.liquid[slot].hover(true);
        self.liquid[slot].press(x, y);
        self.liquid_pressed = Some(item);
        self.liquid_kick = true;
        self.serial = self.serial.wrapping_add(1);
    }

    /// Arrastre con el botón abajo: solo tira de la pieza pulsada.
    pub(crate) fn liquid_drag(&mut self, x: f32, y: f32) {
        let Some(item) = self.liquid_pressed else {
            return;
        };
        self.liquid[item as usize].drag(x, y);
        self.liquid_kick = true;
        self.serial = self.serial.wrapping_add(1);
    }

    /// Suelta sobre la forma dibujada: `true` si cuenta como clic.
    pub(crate) fn liquid_release(
        &mut self,
        item: ControlItem,
        slot: dokka_scene::Rect,
        x: f32,
        y: f32,
    ) -> bool {
        if self.liquid_pressed.take() != Some(item) {
            return false;
        }
        let radius = if item == ControlItem::Music {
            dokka_theme::tray_glass::TILE_RADIUS
        } else {
            slot.height / 2.0
        };
        let clicked = self.liquid[item as usize].release(slot, radius, x, y);
        self.liquid_kick = true;
        self.serial = self.serial.wrapping_add(1);
        clicked
    }

    /// Quita el hover sin soltar lo pulsado (el cursor salió).
    pub(crate) fn liquid_leave(&mut self) {
        if self.liquid_hovered.is_none() {
            return;
        }
        self.liquid_hovered = None;
        for piece in LIQUID_CIRCLES {
            self.liquid[piece as usize].hover(false);
        }
        self.liquid_kick = true;
        self.serial = self.serial.wrapping_add(1);
    }

    /// Avanza las gotas un fotograma. `true` mientras haga falta otro.
    pub(crate) fn liquid_advance(&mut self, seconds: f32) -> bool {
        let mut moving = false;
        for piece in LIQUID_CIRCLES {
            let slot = piece as usize;
            if self.liquid[slot].tick(seconds) {
                moving = true;
            }
        }
        if self.liquid_kick {
            moving = true;
            self.liquid_kick = false;
        }
        self.liquid_moving = moving;
        if moving {
            self.serial = self.serial.wrapping_add(1);
        }
        moving
    }

    /// `true` mientras queda movimiento de gota o acaba de llegar una entrada.
    pub(crate) fn liquid_is_moving(&self) -> bool {
        self.liquid_kick || self.liquid_moving
    }

    /// Gotas para el componente (copias baratas): vacío sin centro.
    pub(crate) fn liquid_motions(&self) -> Vec<(ControlItem, LiquidMotion)> {
        LIQUID_CIRCLES
            .iter()
            .map(|item| (*item, self.liquid[*item as usize]))
            .collect()
    }
}

impl Menubar {
    /// Pieza con gota bajo el cursor, si el centro está abierto sin editar
    /// ni salir. Por su rectángulo de reposo, no por el botón interior.
    pub(crate) fn liquid_circle_at(&self, x: f32, y: f32) -> Option<ControlItem> {
        if self.tray_kind() != Some(TrayKind::ControlCenter) {
            return None;
        }
        if self.is_control_editing() || self.is_control_closing() || self.is_gallery_open() {
            return None;
        }
        let bounds = self.tray_bounds()?;
        control_center_liquid_at(bounds, &self.control_props_for_hit(), x, y)
    }

    /// Props mínimas para el golpe (sin gotas: el golpe usa la rejilla en reposo).
    fn control_props_for_hit(&self) -> dokka_components::control_center_panel::ControlCenterProps {
        // El golpe solo mira celdas, ocultos y brillo: el resto va vacío para
        // no clonar datos del panel en cada movimiento del cursor.
        dokka_components::control_center_panel::ControlCenterProps {
            network: dokka_model::NetworkState {
                kind: dokka_model::NetworkKind::Offline,
                name: String::new(),
                has_internet: false,
                vpn: None,
            },
            volume: dokka_model::VolumeState {
                level: 0.0,
                is_muted: false,
            },
            now_playing: dokka_model::NowPlayingInfo {
                title: String::new(),
                artist: String::new(),
                is_playing: false,
            },
            artwork: None,
            brightness: self.brightness,
            hidden: self.shown.hidden_controls,
            cells: self.shown.control_cells,
            motion: dokka_components::control_center_panel::ControlMotionRects::default(),
            lifted: None,
            ghost: None,
            liquid: Vec::new(),
            volume_swell: Swell::default(),
            brightness_swell: Swell::default(),
        }
    }

    /// Cursor sobre el centro: hover de la pieza bajo él, resto sin luz; si
    /// hay una pulsada, la arrastra. Sin centro no hace nada.
    pub(crate) fn control_liquid_hover(&mut self, x: f32, y: f32) {
        if self.tray_kind() != Some(TrayKind::ControlCenter)
            || self.is_control_editing()
            || self.is_control_closing()
            || self.is_gallery_open()
        {
            return;
        }
        if self.control_motion.grabbed().is_some() {
            return;
        }
        let hovered = self.liquid_circle_at(x, y);
        self.control_motion.liquid_hover(hovered);
        if self.control_motion.liquid_pressed.is_some() {
            self.control_motion.liquid_drag(x, y);
        }
    }

    /// Botón abajo en el centro: arma la gota de la pieza bajo el cursor.
    pub(crate) fn control_liquid_press(&mut self, x: f32, y: f32) {
        if self.is_control_editing() || self.is_control_closing() || self.is_gallery_open() {
            return;
        }
        let Some(item) = self.liquid_circle_at(x, y) else {
            return;
        };
        self.control_motion.liquid_press(item, x, y);
    }

    /// Suelta del centro: decide por su forma dibujada. Los círculos, Red y
    /// Preferencias ejecutan su acción de hoy si fue clic y nada si no. La
    /// música deja seguir el camino de clic de hoy si se soltó dentro de su
    /// rectángulo y no hace nada fuera. Siempre queda suelta y no se cierra.
    pub(crate) fn control_liquid_release(
        &mut self,
        x: f32,
        y: f32,
        bar_width: f32,
    ) -> Option<Option<MenubarAction>> {
        let pressed = self.control_motion.liquid_pressed?;
        let bounds = self.tray_bounds()?;
        let props = self.control_props_for_hit();
        let Some(slot) = control_center_circle_slot(bounds, &props, pressed) else {
            self.control_motion.liquid_pressed = None;
            return Some(None);
        };
        let clicked = self.control_motion.liquid_release(pressed, slot, x, y);
        if pressed == ControlItem::Music {
            let inside =
                x >= slot.x && x < slot.x + slot.width && y >= slot.y && y < slot.y + slot.height;
            if inside {
                return None;
            }
            return Some(None);
        }
        if clicked {
            return Some(circle_action(pressed, bar_width, self));
        }
        // Se soltó fuera de su forma (o sobre otro control): sin acción y
        // el centro sigue abierto.
        Some(None)
    }

    /// Gotas para pintar: vacío al editar, con galería o sin centro.
    pub(crate) fn control_liquid_motions(&self) -> Vec<(ControlItem, LiquidMotion)> {
        if self.tray_kind() != Some(TrayKind::ControlCenter)
            || self.is_control_editing()
            || self.is_gallery_open()
        {
            return Vec::new();
        }
        self.control_motion.liquid_motions()
    }
}
