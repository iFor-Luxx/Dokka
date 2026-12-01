use dokka_scene::Scene;

use crate::CompositionError;
use crate::scene_renderer::SceneRenderer;

impl SceneRenderer {
    /// Dibuja la ventana blanca de actualización en su propio árbol visual.
    pub fn draw_update(&mut self, scene: &Scene) -> std::result::Result<(), CompositionError> {
        let layers = self.update_layers.take();
        let root = &self.update.root;
        // Se toma prestado lo necesario sin pelear con el préstamo mutable.
        let (compositor, painter) = (&self.compositor, &self.painter);
        self.update_layers = Some(Self::apply_tree(compositor, painter, root, layers, scene)?);
        Ok(())
    }
}
