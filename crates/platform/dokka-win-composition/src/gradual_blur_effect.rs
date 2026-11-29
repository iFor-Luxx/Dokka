//! Desenfoque de borde duro para la franja de Preferencias.
//!
//! Grafo con un solo `D2D1GaussianBlur` sobre el `backdrop` de la propia
//! ventana. El degradado vertical se logra apilando varias capas con este
//! mismo efecto (ver `gradual_blur_layer`): aquí solo vive la fábrica
//! compartida. Solo el radio es animable (`Blur.BlurAmount`). El borde del
//! desenfoque es DURO para no oscurecer los laterales. El Launchpad y el
//! instalador siguen con su propia fábrica (`blur_effect`).
//!
//! Módulos y firmas comprobados en `windows` 0.62:
//! - `windows::Graphics::Effects::{IGraphicsEffect, IGraphicsEffectSource}`
//!   (feature `Graphics_Effects`).
//! - `windows::Win32::System::WinRT::Graphics::Direct2D::IGraphicsEffectD2D1Interop`
//!   (feature `Win32_System_WinRT_Graphics_Direct2D`).
//! - `windows::Win32::Graphics::Direct2D::CLSID_D2D1GaussianBlur`
//!   (feature `Win32_Graphics_Direct2D`).
//! - `windows::Foundation::PropertyValue::{CreateSingle, CreateUInt32}`
//!   (feature `Foundation`).
//!
//! No pide features nuevas: las cuatro ya las usa `blur_effect`.

use windows::Foundation::{IPropertyValue, PropertyValue};
use windows::Graphics::Effects::{
    IGraphicsEffect, IGraphicsEffect_Impl, IGraphicsEffectSource, IGraphicsEffectSource_Impl,
};
use windows::UI::Composition::{
    CompositionEffectFactory, CompositionEffectSourceParameter, Compositor,
};
use windows::Win32::Foundation::E_INVALIDARG;
use windows::Win32::Graphics::Direct2D::CLSID_D2D1GaussianBlur;
use windows::Win32::System::WinRT::Graphics::Direct2D::{
    GRAPHICS_EFFECT_PROPERTY_MAPPING, GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT,
    IGraphicsEffectD2D1Interop, IGraphicsEffectD2D1Interop_Impl,
};
use windows::core::{Error, GUID, HSTRING, Interface, Result};
use windows_collections::IIterable;
use windows_core::implement;

/// Fuente del fondo (el `backdrop`) dentro del efecto.
pub(crate) const BACKDROP_NAME: &str = "backdrop";
/// Propiedad animable del radio.
pub(crate) const GRADUAL_ANIMATABLE: &str = "Blur.BlurAmount";
/// Nombre del desenfoque: el mismo que en `blur_effect` para reutilizar la
/// misma propiedad animable.
const VEIL_INNER_NAME: &str = "Blur";
/// Propiedad del radio dentro del desenfoque.
const VEIL_BLUR_AMOUNT_NAME: &str = "BlurAmount";
/// Optimización de velocidad, como en `blur_effect`.
const VEIL_BLUR_OPTIMIZATION_SPEED: u32 = 0;
/// Borde DURO (`D2D1_BORDER_MODE_HARD = 1`): no oscurece los laterales.
const VEIL_BLUR_BORDER_MODE_HARD: u32 = 1;

/// Desenfoque gaussiano con borde duro y una sola fuente: solo el radio
/// (índice 0) cambia. `IGraphicsEffectSource` va en la lista aunque
/// `IGraphicsEffect` ya la requiera: si falta, el compositor no la
/// encuentra y rechaza el efecto.
#[implement(IGraphicsEffect, IGraphicsEffectSource, IGraphicsEffectD2D1Interop)]
struct VeilBlur {
    amount: f32,
    source: IGraphicsEffectSource,
}

impl IGraphicsEffectSource_Impl for VeilBlur_Impl {}

impl IGraphicsEffect_Impl for VeilBlur_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok(HSTRING::from(VEIL_INNER_NAME))
    }

    fn SetName(&self, _name: &HSTRING) -> Result<()> {
        Ok(())
    }
}

impl IGraphicsEffectD2D1Interop_Impl for VeilBlur_Impl {
    fn GetEffectId(&self) -> Result<GUID> {
        Ok(CLSID_D2D1GaussianBlur)
    }

    fn GetNamedPropertyMapping(
        &self,
        name: &windows_core::PCWSTR,
        index: *mut u32,
        mapping: *mut GRAPHICS_EFFECT_PROPERTY_MAPPING,
    ) -> Result<()> {
        // SAFETY: el sistema de efectos entrega una cadena terminada en cero
        // válida durante la llamada.
        let requested = unsafe { name.to_string() }.map_err(|_| Error::from(E_INVALIDARG))?;
        if requested != VEIL_BLUR_AMOUNT_NAME {
            return Err(Error::from(E_INVALIDARG));
        }
        // SAFETY: el sistema garantiza punteros válidos para escribir el índice
        // y el modo de la propiedad pedida.
        unsafe {
            index.write(0);
            mapping.write(GRAPHICS_EFFECT_PROPERTY_MAPPING_DIRECT);
        }
        Ok(())
    }

    fn GetPropertyCount(&self) -> Result<u32> {
        Ok(3)
    }

    fn GetProperty(&self, index: u32) -> Result<IPropertyValue> {
        if index == 0 {
            PropertyValue::CreateSingle(self.amount)?.cast()
        } else if index == 1 {
            PropertyValue::CreateUInt32(VEIL_BLUR_OPTIMIZATION_SPEED)?.cast()
        } else if index == 2 {
            PropertyValue::CreateUInt32(VEIL_BLUR_BORDER_MODE_HARD)?.cast()
        } else {
            Err(Error::from(E_INVALIDARG))
        }
    }

    fn GetSource(&self, index: u32) -> Result<IGraphicsEffectSource> {
        if index != 0 {
            return Err(Error::from(E_INVALIDARG));
        }
        Ok(self.source.clone())
    }

    fn GetSourceCount(&self) -> Result<u32> {
        Ok(1)
    }
}

/// Crea la fábrica del desenfoque con `Blur.BlurAmount` como propiedad
/// animable. El fondo se engancha con `SetSourceParameter` al crear cada
/// pincel.
pub(crate) fn create_gradual_blur_factory(
    compositor: &Compositor,
) -> Result<CompositionEffectFactory> {
    let backdrop_param = CompositionEffectSourceParameter::Create(&HSTRING::from(BACKDROP_NAME))?;
    let backdrop_source: IGraphicsEffectSource = backdrop_param.cast()?;
    let effect: IGraphicsEffect = VeilBlur {
        amount: 0.0,
        source: backdrop_source,
    }
    .into();
    let animatable: IIterable<HSTRING> = vec![HSTRING::from(GRADUAL_ANIMATABLE)].into();
    compositor.CreateEffectFactoryWithProperties(&effect, &animatable)
}
