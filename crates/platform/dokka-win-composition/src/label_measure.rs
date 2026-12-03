use dokka_scene::Label;

/// Última medida del texto de la etiqueta: medir va a Windows, así que
/// solo se repite si cambia contenido, tamaño o escala (el peso es siempre
/// normal y la familia la fija `TextPainter`).
#[derive(Debug, Clone)]
pub(crate) struct LabelMeasure {
    pub(crate) content: String,
    pub(crate) size_bits: u32,
    pub(crate) scale_bits: u32,
    pub(crate) size: (f32, f32),
}

impl LabelMeasure {
    pub(crate) fn matches(&self, label: &Label, scale_bits: u32) -> bool {
        self.content == label.text
            && self.size_bits == label.font_size.to_bits()
            && self.scale_bits == scale_bits
    }
}
