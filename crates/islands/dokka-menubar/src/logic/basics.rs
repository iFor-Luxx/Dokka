//! Datos básicos de la barra: app, reloj y aperturas.
//!
//! Solo lee y guarda; no decide ni dibuja.

use super::TrayKind;
use crate::Menubar;

impl Menubar {
    pub fn set_app(&mut self, name: String) {
        self.app_name = name;
    }

    pub fn set_clock(&mut self, text: String) {
        self.clock = text;
    }

    pub fn set_today(&mut self, year: u16, month: u16, day: u16) {
        self.today = (year, month, day);
    }

    /// Guarda si la semana del calendario empieza en lunes (Dokka).
    pub fn set_week_start(&mut self, monday_first: bool) {
        self.week_monday = monday_first;
    }

    pub fn app_name(&self) -> &str {
        &self.app_name
    }

    pub fn clock_text(&self) -> &str {
        &self.clock
    }

    pub fn is_menu_open(&self) -> bool {
        self.menu.is_some()
    }

    pub fn is_calendar_open(&self) -> bool {
        self.calendar.is_some()
    }

    pub fn is_tray_open(&self) -> bool {
        self.tray.is_some()
    }

    pub fn tray_kind(&self) -> Option<TrayKind> {
        self.tray.map(|open| open.kind)
    }

    pub(crate) fn calendar_month_offset(&self) -> i32 {
        self.calendar.map(|open| open.month_offset).unwrap_or(0)
    }

    pub fn highlighted(&self) -> Option<usize> {
        self.menu.as_ref().and_then(|menu| menu.highlighted)
    }

    pub fn close_menu(&mut self) {
        self.menu = None;
        self.icon_hovered = false;
    }

    pub fn close_calendar(&mut self) {
        self.calendar = None;
        self.nav_hovered = None;
        self.clock_hovered = false;
    }
}
