use dokka_win_surface::SurfaceHandle;

/// Ventanas que dibuja el compositor, cada una en su árbol visual.
pub struct WindowHandles {
    pub main: SurfaceHandle,
    pub above: SurfaceHandle,
    pub launchpad: SurfaceHandle,
    /// Vista grande, por debajo del dock.
    pub preview: SurfaceHandle,
    pub settings: SurfaceHandle,
    pub menubar: SurfaceHandle,
    pub update: SurfaceHandle,
}
