//! Sincronización del cristal fundido dentro de `OverlayLayers`.
//!
//! Los fluidos no forman parte de `matches`: crecen cuando hacen falta y los
//! que sobran se ocultan, sin destruirse. Mientras una pieza es miembro de
//! una fusión pintada, su cristal, su tinte y su sombra sueltos se ocultan
//! (su contenido sigue visible); si crear o actualizar el fluido falla, esas
//! piezas se quedan visibles sueltas.

use dokka_scene::Overlay;
use windows::UI::Composition::{Compositor, ContainerVisual};
use windows::core::Result;

use crate::fluid_layer::FluidLayer;
use crate::overlay_layers::OverlayLayers;

/// Contenedor del fluido bajo los grupos de piezas (se insertan encima).
pub(crate) fn create_fluid_container(
    compositor: &Compositor,
    parent: &ContainerVisual,
) -> Result<ContainerVisual> {
    let fluid = compositor.CreateContainerVisual()?;
    parent.Children()?.InsertAtTop(&fluid)?;
    Ok(fluid)
}

impl OverlayLayers {
    /// Crea, reutiliza u oculta los fluidos según `overlay.fused`, sin fallar
    /// nunca: el error queda en piezas sueltas visibles.
    pub(crate) fn sync_fluid(&mut self, compositor: &Compositor, overlay: &Overlay) {
        let Some(container) = self.fluid_container.clone() else {
            return;
        };
        let mut painted = vec![false; overlay.fused.len()];
        for (index, fused) in overlay.fused.iter().enumerate() {
            if index < self.fluids.len() {
                if self.fluids[index]
                    .update(compositor, fused, overlay.tile_shadow)
                    .is_ok()
                {
                    self.fluids[index].set_visible(true);
                    painted[index] = true;
                } else {
                    self.fluids[index].set_visible(false);
                }
            } else {
                match FluidLayer::add(compositor, &container, fused, overlay.tile_shadow) {
                    Ok(layer) => {
                        self.fluids.push(layer);
                        painted[index] = true;
                    }
                    Err(_) => {
                        // AISLAMIENTO: esas piezas se quedan visibles sueltas.
                    }
                }
            }
        }
        for (index, layer) in self.fluids.iter().enumerate() {
            if index >= overlay.fused.len() {
                layer.set_visible(false);
            }
        }
        self.apply_fluid_visibility(overlay, &painted);
    }

    /// Oculta el fluido y muestra los cristales sueltos antes de la salida.
    pub(crate) fn hide_fluid(&self) {
        for layer in &self.fluids {
            layer.set_visible(false);
        }
        self.show_tiles();
    }

    /// Oculta el cristal, el tinte y la sombra sueltos de cada pieza fundida.
    fn apply_fluid_visibility(&self, overlay: &Overlay, painted: &[bool]) {
        let mut hidden = vec![false; self.tiles.len()];
        for (fused, ok) in overlay.fused.iter().zip(painted.iter()) {
            if *ok {
                for member in &fused.members {
                    if let Some(slot) = hidden.get_mut(*member) {
                        *slot = true;
                    }
                }
            }
        }
        for (index, layer) in self.tiles.iter().enumerate() {
            let hide = hidden.get(index).copied().unwrap_or(false);
            if let Some(glass) = &layer.glass {
                let _ = glass.SetIsVisible(!hide);
            }
            let _ = layer.tint.SetIsVisible(!hide);
            if let Some(shadow) = self.tile_shadows.get(index).and_then(|slot| slot.as_ref()) {
                let _ = shadow.set_visible(!hide);
            }
        }
    }

    /// Vuelve a mostrar todos los cristales sueltos.
    fn show_tiles(&self) {
        for layer in &self.tiles {
            if let Some(glass) = &layer.glass {
                let _ = glass.SetIsVisible(true);
            }
            let _ = layer.tint.SetIsVisible(true);
        }
        for shadow in self.tile_shadows.iter().flatten() {
            let _ = shadow.set_visible(true);
        }
    }
}
