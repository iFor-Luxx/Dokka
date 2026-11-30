//! El cristal tras la página: la pantalla real del usuario, en vivo y difuminada.
//!
//! Es el mismo `HostBackdropBrush` que usa el Dock. Windows fija cuánto
//! difumina; lo gradual es que la capa aparece poco a poco.
use windows::Foundation::TimeSpan;
use windows::System::DispatcherQueueController;
use windows::UI::Composition::Desktop::DesktopWindowTarget;
use windows::UI::Composition::{Compositor, SpriteVisual};
use windows::Win32::Foundation::HWND;
use windows::Win32::System::WinRT::Composition::ICompositorDesktopInterop;
use windows::Win32::System::WinRT::{
    CreateDispatcherQueueController, DQTAT_COM_STA, DQTYPE_THREAD_CURRENT, DispatcherQueueOptions,
};
use windows::core::{HSTRING, Interface, Result};
use windows_numerics::Vector2;

/// Como `BLUR_DELAY` y `BLUR_SECONDS` de la página, para que vayan juntos.
const DELAY_SECONDS: f32 = 0.8;
const BLUR_SECONDS: f32 = 2.8;

/// Capa de cristal a pantalla completa, detrás de la página.
pub(crate) struct Backdrop {
    glass: SpriteVisual,
    compositor: Compositor,
    _target: DesktopWindowTarget,
    // Va al final: el compositor necesita la cola mientras exista.
    _queue: DispatcherQueueController,
}

impl Backdrop {
    /// La prepara invisible: de entrada la pantalla se ve nítida.
    pub(crate) fn attach(window: HWND) -> Result<Self> {
        let options = DispatcherQueueOptions {
            dwSize: size_of::<DispatcherQueueOptions>() as u32,
            threadType: DQTYPE_THREAD_CURRENT,
            apartmentType: DQTAT_COM_STA,
        };
        // SAFETY: `options` está inicializada y declara su propio tamaño.
        let queue = unsafe { CreateDispatcherQueueController(options)? };
        let compositor = Compositor::new()?;
        let interop: ICompositorDesktopInterop = compositor.cast()?;
        // SAFETY: la ventana es de este hilo. `false`: por detrás de la página.
        let target = unsafe { interop.CreateDesktopWindowTarget(window, false)? };
        let glass = compositor.CreateSpriteVisual()?;
        glass.SetRelativeSizeAdjustment(Vector2 { X: 1.0, Y: 1.0 })?;
        glass.SetBrush(&compositor.CreateHostBackdropBrush()?)?;
        glass.SetOpacity(0.0)?;
        target.SetRoot(&glass)?;
        Ok(Self {
            glass,
            compositor,
            _target: target,
            _queue: queue,
        })
    }

    /// Deja la pantalla nítida al instante.
    pub(crate) fn clear(&self) -> Result<()> {
        self.glass.StopAnimation(&HSTRING::from("Opacity"))?;
        self.glass.SetOpacity(0.0)
    }

    /// Difumina la pantalla poco a poco.
    pub(crate) fn blur(&self) -> Result<()> {
        let total = DELAY_SECONDS + BLUR_SECONDS;
        let animation = self.compositor.CreateScalarKeyFrameAnimation()?;
        animation.InsertKeyFrame(0.0, 0.0)?;
        animation.InsertKeyFrame(DELAY_SECONDS / total, 0.0)?;
        animation.InsertKeyFrame(1.0, 1.0)?;
        animation.SetDuration(TimeSpan {
            Duration: (total * 10_000_000.0) as i64,
        })?;
        self.glass
            .StartAnimation(&HSTRING::from("Opacity"), &animation)
    }
}
