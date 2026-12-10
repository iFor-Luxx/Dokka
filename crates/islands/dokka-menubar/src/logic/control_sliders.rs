//! Tiradores del Centro de control: se abren en gota mientras se mantienen.
//!
//! Guarda un `Swell` por deslizador (Sonido y Pantalla). Botón abajo sobre un
//! deslizador hace `press`; al soltar hace `release`. El shell avanza un paso
//! por fotograma y repinta mientras algo cambie.

use crate::Menubar;

impl Menubar {
    /// Suelta los dos tiradores del centro.
    pub(crate) fn release_control_swells(&mut self) {
        self.control_volume_swell.release();
        self.control_brightness_swell.release();
    }

    /// Avanza los dos tiradores; `true` mientras algo cambie.
    pub fn tick_control_sliders(&mut self, seconds: f32) -> bool {
        let seconds = seconds.clamp(0.0, 0.05);
        let volume = self.control_volume_swell.tick(seconds);
        let brightness = self.control_brightness_swell.tick(seconds);
        volume || brightness
    }

    /// `true` mientras algún tirador deba avanzar por fotogramas. Recién
    /// pulsado, la lente aún mide cero: cuenta ya que le falta crecer, o la
    /// animación nunca arrancaría.
    pub fn is_control_sliders_animating(&self) -> bool {
        for swell in [&self.control_volume_swell, &self.control_brightness_swell] {
            if swell.lift() != f32::from(u8::from(swell.is_pressed())) {
                return true;
            }
        }
        false
    }
}
