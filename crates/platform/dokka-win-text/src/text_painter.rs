use crate::text_format_cache::{ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, FormatKey, TextFormatCache};

use windows::Win32::Graphics::Direct2D::Common::D2D_RECT_F;
use windows::Win32::Graphics::Direct2D::{
    D2D1_DRAW_TEXT_OPTIONS_NONE, ID2D1DeviceContext, ID2D1SolidColorBrush,
};
use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FACTORY_TYPE_SHARED, DWRITE_MEASURING_MODE_NATURAL, DWRITE_TEXT_METRICS,
    DWriteCreateFactory, IDWriteFactory, IDWriteFactory3, IDWriteFactory5, IDWriteFontCollection,
    IDWriteInMemoryFontFileLoader,
};
use windows::core::{HSTRING, Interface, Result};

/// Caja generosa alrededor del centro para que nada se parta en líneas.
const BOX_HALF_SIDE: f32 = 600.0;

/// Familia de la fuente de iconos dentro del TTF de Lucide.
const ICON_FAMILY: &str = "lucide";

/// Texto de una línea colocado en un punto.
#[derive(Debug, Clone, Copy)]
pub struct CenteredText<'a> {
    pub text: &'a str,
    pub x: f32,
    pub y: f32,
    pub size: f32,
    pub is_bold: bool,
    /// `true` alinea a la izquierda en `x`; con `align_right` a la derecha;
    /// ambos falsos centra en `x`.
    pub align_left: bool,
    /// `true` alinea a la derecha en `x`; manda sobre el centrado, no sobre
    /// `align_left`.
    pub align_right: bool,
}

impl<'a> CenteredText<'a> {
    /// Texto centrado en el punto, como antes.
    pub fn centered(text: &'a str, x: f32, y: f32, size: f32, is_bold: bool) -> Self {
        Self {
            text,
            x,
            y,
            size,
            is_bold,
            align_left: false,
            align_right: false,
        }
    }
}

#[derive(Debug)]
pub struct TextPainter {
    factory: IDWriteFactory,
    /// Mantiene viva la fuente en memoria mientras se usa.
    _icon_loader: IDWriteInMemoryFontFileLoader,
    /// Caché acotada de formatos ya creados, por familia, tamaño, peso y alineación.
    formats: TextFormatCache,
}

impl TextPainter {
    /// `family` es el nombre de la fuente; lo decide quien usa el pintor.
    /// `icon_bytes` son los bytes `&'static` de la fuente de iconos.
    pub fn new(family: &str, icon_bytes: &'static [u8]) -> Result<Self> {
        // SAFETY: crea la fábrica compartida de DirectWrite.
        let factory: IDWriteFactory = unsafe { DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)? };
        let (loader, collection) = Self::load_icons(&factory, icon_bytes)?;
        let family = HSTRING::from(family);
        let icon_family = HSTRING::from(ICON_FAMILY);
        let formats = TextFormatCache::new(factory.clone(), family, icon_family, collection);
        Ok(Self {
            factory,
            _icon_loader: loader,
            formats,
        })
    }

    /// Ancho y alto que ocupa el texto en una línea.
    pub fn measure(&self, text: &str, size: f32, is_bold: bool) -> Result<(f32, f32)> {
        let characters: Vec<u16> = text.encode_utf16().collect();
        let key = FormatKey {
            icons: false,
            size_bits: size.to_bits(),
            is_bold,
            align: ALIGN_CENTER,
        };
        let format = self.formats.format_for(key)?;
        let mut metrics = DWRITE_TEXT_METRICS::default();
        // SAFETY: las cadenas viven durante la llamada y `metrics` es escribible.
        unsafe {
            let layout = self.factory.CreateTextLayout(
                &characters,
                &format,
                BOX_HALF_SIDE * 2.0,
                BOX_HALF_SIDE,
            )?;
            layout.GetMetrics(&mut metrics)?;
        }
        Ok((metrics.widthIncludingTrailingWhitespace, metrics.height))
    }

    /// Debe llamarse entre el inicio y el fin del dibujo de `context`.
    pub fn draw(
        &self,
        context: &ID2D1DeviceContext,
        brush: &ID2D1SolidColorBrush,
        text: CenteredText<'_>,
    ) -> Result<()> {
        let characters: Vec<u16> = text.text.encode_utf16().collect();
        let align = if text.align_left {
            ALIGN_LEFT
        } else if text.align_right {
            ALIGN_RIGHT
        } else {
            ALIGN_CENTER
        };
        let format = self.formats.format_for(FormatKey {
            icons: false,
            size_bits: text.size.to_bits(),
            is_bold: text.is_bold,
            align,
        })?;
        let area = if text.align_left {
            D2D_RECT_F {
                left: text.x,
                top: text.y - BOX_HALF_SIDE,
                right: text.x + BOX_HALF_SIDE * 2.0,
                bottom: text.y + BOX_HALF_SIDE,
            }
        } else if text.align_right {
            D2D_RECT_F {
                left: text.x - BOX_HALF_SIDE * 2.0,
                top: text.y - BOX_HALF_SIDE,
                right: text.x,
                bottom: text.y + BOX_HALF_SIDE,
            }
        } else {
            D2D_RECT_F {
                left: text.x - BOX_HALF_SIDE,
                top: text.y - BOX_HALF_SIDE,
                right: text.x + BOX_HALF_SIDE,
                bottom: text.y + BOX_HALF_SIDE,
            }
        };
        // SAFETY: las cadenas y el rectángulo viven durante las llamadas.
        // La alineación ya viene fijada en el formato cacheado.
        unsafe {
            context.DrawText(
                &characters,
                &format,
                &area,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }

    /// Dibuja un glifo de la fuente de iconos, centrado en (`x`, `y`).
    /// Debe llamarse entre el inicio y el fin del dibujo de `context`.
    pub fn draw_glyph(
        &self,
        context: &ID2D1DeviceContext,
        brush: &ID2D1SolidColorBrush,
        glyph: char,
        x: f32,
        y: f32,
        size: f32,
    ) -> Result<()> {
        let mut encoded = [0u16; 2];
        let characters = glyph.encode_utf16(&mut encoded);
        let format = self.formats.format_for(FormatKey {
            icons: true,
            size_bits: size.to_bits(),
            is_bold: false,
            align: ALIGN_CENTER,
        })?;
        let area = D2D_RECT_F {
            left: x - BOX_HALF_SIDE,
            top: y - BOX_HALF_SIDE,
            right: x + BOX_HALF_SIDE,
            bottom: y + BOX_HALF_SIDE,
        };
        // SAFETY: el formato, las cadenas y el rectángulo viven durante las llamadas.
        // La alineación ya viene fijada en el formato cacheado.
        unsafe {
            context.DrawText(
                characters,
                &format,
                &area,
                brush,
                D2D1_DRAW_TEXT_OPTIONS_NONE,
                DWRITE_MEASURING_MODE_NATURAL,
            );
        }
        Ok(())
    }

    /// Carga la fuente de iconos en memoria una sola vez y devuelve
    /// el cargador (que debe seguir vivo) y su colección propia.
    /// Requiere Windows 10 1703+ (`IDWriteFactory5`).
    fn load_icons(
        factory: &IDWriteFactory,
        bytes: &'static [u8],
    ) -> Result<(IDWriteInMemoryFontFileLoader, IDWriteFontCollection)> {
        // SAFETY: `factory` es la fábrica compartida y los objetos COM
        // viven en este hilo; `bytes` es `&'static` y sigue vivo.
        unsafe {
            let factory5: IDWriteFactory5 = factory.cast()?;
            let loader = factory5.CreateInMemoryFontFileLoader()?;
            factory.RegisterFontFileLoader(&loader)?;
            let font_file = loader.CreateInMemoryFontFileReference(
                factory,
                bytes.as_ptr().cast(),
                bytes.len() as u32,
                None,
            )?;
            let builder = factory5.CreateFontSetBuilder()?;
            builder.AddFontFile(&font_file)?;
            let font_set = builder.CreateFontSet()?;
            let factory3: IDWriteFactory3 = factory.cast()?;
            let collection = factory3.CreateFontCollectionFromFontSet(&font_set)?;
            let icons: IDWriteFontCollection = collection.cast()?;
            Ok((loader, icons))
        }
    }
}
