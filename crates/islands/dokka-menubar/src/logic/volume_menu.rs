//! Menú de salidas de una app: es el Dropdown Menu compacto tal cual.
//!
//! Copia `demos/volume_panel/src/menu.rs` de la librería: mismos campos
//! (`plate`, `flex`, `held_from`, `pushed_from`), mismos nombres y mismo
//! orden. La entrada vive en `volume_menu_input`.

use dokka_components::dropdown_menu::{
    DropdownDrop, DropdownRow, DropdownStyle, IconBuilder, dropdown_menu, dropdown_menu_size,
};
use dokka_components::volume_panel::{
    volume_output_button, volume_output_menu_bounds, volume_output_rows,
};
use dokka_icons::{headphones, monitor, speakers};
use dokka_scene::{Rect, Shadow};

use crate::motion::{glide_plate, settle_flex};
use crate::Menubar;

/// Lo que hay que arrastrar desde el botón para elegir al soltar.
pub(crate) const DRAG: f32 = 8.0;
/// El icono de cada salida, en su orden, como en la demo.
pub(crate) const DEVICES: [IconBuilder; 3] = [speakers, headphones, monitor];

/// Menú de salidas de una app del mezclador, abierto o cerrándose.
#[derive(Debug)]
pub(crate) struct VolumeOutputMenu {
    /// App de cuyo botón salió.
    pub(crate) app: usize,
    pub(crate) drop: DropdownDrop,
    pub(crate) highlighted: Option<usize>,
    /// Por dónde va el resaltado, que se desliza.
    pub(crate) plate: Option<f32>,
    /// Lo que cede al pulsarlo: escala y desplazamiento.
    pub(crate) flex: (f32, f32, f32),
    /// Dónde se pulsó el botón, mientras no se suelte.
    pub(crate) held_from: Option<(f32, f32)>,
    /// Dónde se pulsó el menú, mientras no se suelte.
    pub(crate) pushed_from: Option<(f32, f32)>,
    /// Huella del movimiento: cambia cada fotograma mientras la gota, el
    /// resaltado o la flexión se mueven.
    pub(crate) motion: u32,
}

impl VolumeOutputMenu {
    pub(crate) fn open(app: usize, from: (f32, f32)) -> Self {
        let mut drop = DropdownDrop::default();
        drop.set(true);
        Self {
            app,
            drop,
            highlighted: None,
            plate: None,
            flex: (1.0, 0.0, 0.0),
            held_from: Some(from),
            pushed_from: None,
            motion: 1,
        }
    }

    pub(crate) fn hovering(&self) -> bool {
        self.highlighted.is_some()
    }

    /// Avanza la gota, el resaltado y la flexión; `true` si hay que repintar.
    pub(crate) fn tick(
        &mut self,
        seconds: f32,
        outputs: &[dokka_model::AudioOutput],
        theme: &dokka_theme::Theme,
    ) -> bool {
        let top = self.highlighted.and_then(|index| {
            let rows = volume_output_rows(outputs, &DEVICES, None);
            let size = dropdown_menu_size(DropdownStyle::Compact, &rows);
            let area = Rect {
                x: 0.0,
                y: 0.0,
                width: size.width,
                height: size.height,
            };
            let menu = dropdown_menu(theme, DropdownStyle::Compact, area, &rows, Some(index));
            menu.highlight.map(|row| row.bounds.y)
        });
        let dropping = self.drop.tick(seconds);
        let gliding = glide_plate(&mut self.plate, top, seconds);
        let flexing = settle_flex(&mut self.flex, self.pushed_from.is_some(), seconds);
        dropping || gliding || flexing
    }

    /// `true` si el menú abierto cubre ese punto.
    pub(crate) fn covers(&self, bounds: Rect, x: f32, y: f32) -> bool {
        self.drop.is_open() && contains(bounds, x, y)
    }
}

impl Menubar {
    /// Abre el menú de salidas de la app desde su botón.
    pub(crate) fn open_volume_menu(&mut self, index: usize, at: (f32, f32)) {
        if index >= self.audio_apps.len() {
            return;
        }
        self.volume_menu = Some(VolumeOutputMenu::open(index, at));
        self.volume_hovered = None;
    }

    /// `true` si el menú está abierto y se queda con la entrada.
    pub fn volume_menu_open(&self) -> bool {
        self.volume_menu
            .as_ref()
            .is_some_and(|menu| menu.drop.is_open())
    }

    /// Filas del menú de la app abierta, con la elegida marcada.
    pub(crate) fn menu_rows(&self) -> Option<Vec<DropdownRow>> {
        let menu = self.volume_menu.as_ref()?;
        let chosen = self.app_volumes().get(menu.app).and_then(|app| app.output);
        Some(volume_output_rows(&self.audio_outputs, &DEVICES, chosen))
    }

    pub(crate) fn menu_button(&self, index: usize) -> Option<Rect> {
        let bounds = self.tray_bounds()?;
        let apps = self.app_volumes();
        let mixer = self.volume_mixer_for(&apps)?;
        volume_output_button(bounds, index, &self.audio_outputs, &mixer)
    }

    /// Dónde va el menú abierto en esta pantalla.
    pub(crate) fn volume_menu_bounds(&self, screen: Rect) -> Option<Rect> {
        let menu = self.volume_menu.as_ref()?;
        let button = self.menu_button(menu.app)?;
        let rows = self.menu_rows()?;
        Some(volume_output_menu_bounds(button, &rows, screen))
    }

    /// Tema del menú compacto, de la librería.
    pub(crate) fn menu_theme(&self) -> dokka_theme::Theme {
        let mut theme = (*self.theme).clone();
        theme.menu.background = dokka_scene::Color::rgba(255, 255, 255, 150);
        theme.menu.border = dokka_scene::Color::rgba(0, 0, 0, 26);
        theme
    }

    /// Escape con el menú abierto: lo cierra con su gota.
    pub fn cancel_volume_menu(&mut self) {
        if let Some(menu) = self.volume_menu.as_mut() {
            menu.drop.set(false);
        }
    }
}

pub(crate) fn contains(area: Rect, x: f32, y: f32) -> bool {
    x >= area.x && x <= area.x + area.width && y >= area.y && y <= area.y + area.height
}
