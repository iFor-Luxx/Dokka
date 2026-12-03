use std::cell::RefCell;

use windows::Win32::Graphics::DirectWrite::{
    DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_WEIGHT_NORMAL,
    DWRITE_FONT_WEIGHT_SEMI_BOLD, DWRITE_PARAGRAPH_ALIGNMENT_CENTER, DWRITE_TEXT_ALIGNMENT_CENTER,
    DWRITE_TEXT_ALIGNMENT_LEADING, DWRITE_TEXT_ALIGNMENT_TRAILING, IDWriteFactory,
    IDWriteFontCollection, IDWriteTextFormat,
};
use windows::core::{HSTRING, Result, w};

/// Cuántos formatos se guardan como mucho: basta para las familias
/// (texto e iconos) por los tamaños, pesos y alineaciones en uso.
const FORMAT_CACHE_CAP: usize = 32;

/// Alineaciones posibles en la caché, como en `CenteredText`.
pub(crate) const ALIGN_CENTER: u8 = 0;
pub(crate) const ALIGN_LEFT: u8 = 1;
pub(crate) const ALIGN_RIGHT: u8 = 2;

/// Lo que distingue un `IDWriteTextFormat`: familia (texto o iconos),
/// tamaño, peso (negrita o no) y alineación. Estilo, estirado e idioma
/// son siempre los mismos (`NORMAL`, `NORMAL`, `es-ES`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct FormatKey {
    pub(crate) icons: bool,
    pub(crate) size_bits: u32,
    pub(crate) is_bold: bool,
    pub(crate) align: u8,
}

/// Formatos ya creados: `CreateTextFormat` obliga a Windows a resolver
/// la fuente, así que se reutilizan. Solo los toca un hilo.
#[derive(Debug)]
pub(crate) struct TextFormatCache {
    factory: IDWriteFactory,
    text_family: HSTRING,
    icon_family: HSTRING,
    icon_collection: IDWriteFontCollection,
    entries: RefCell<Vec<(FormatKey, IDWriteTextFormat)>>,
}

impl TextFormatCache {
    pub(crate) fn new(
        factory: IDWriteFactory,
        text_family: HSTRING,
        icon_family: HSTRING,
        icon_collection: IDWriteFontCollection,
    ) -> Self {
        Self {
            factory,
            text_family,
            icon_family,
            icon_collection,
            entries: RefCell::new(Vec::new()),
        }
    }

    /// Formato ya creado si existe; si no, se crea, se guarda y se devuelve.
    /// La caché está acotada: al llenarse se tira el más antiguo.
    pub(crate) fn format_for(&self, key: FormatKey) -> Result<IDWriteTextFormat> {
        if let Some((_, format)) = self
            .entries
            .borrow()
            .iter()
            .find(|(known, _)| *known == key)
        {
            return Ok(format.clone());
        }
        let format = self.create_format(key)?;
        let mut entries = self.entries.borrow_mut();
        if entries.len() >= FORMAT_CACHE_CAP {
            entries.remove(0);
        }
        entries.push((key, format.clone()));
        Ok(format)
    }

    fn create_format(&self, key: FormatKey) -> Result<IDWriteTextFormat> {
        // Solo hay dos pesos en uso: normal y seminegrita.
        let weight = if key.is_bold {
            DWRITE_FONT_WEIGHT_SEMI_BOLD
        } else {
            DWRITE_FONT_WEIGHT_NORMAL
        };
        let align = match key.align {
            ALIGN_LEFT => DWRITE_TEXT_ALIGNMENT_LEADING,
            ALIGN_RIGHT => DWRITE_TEXT_ALIGNMENT_TRAILING,
            _ => DWRITE_TEXT_ALIGNMENT_CENTER,
        };
        // SAFETY: las familias y la colección viven con el pintor.
        unsafe {
            let (family, collection) = if key.icons {
                (&self.icon_family, Some(&self.icon_collection))
            } else {
                (&self.text_family, None)
            };
            let format = self.factory.CreateTextFormat(
                family,
                collection,
                weight,
                DWRITE_FONT_STYLE_NORMAL,
                DWRITE_FONT_STRETCH_NORMAL,
                f32::from_bits(key.size_bits),
                w!("es-ES"),
            )?;
            format.SetTextAlignment(align)?;
            format.SetParagraphAlignment(DWRITE_PARAGRAPH_ALIGNMENT_CENTER)?;
            Ok(format)
        }
    }
}
