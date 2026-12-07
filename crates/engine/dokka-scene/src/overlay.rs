use crate::{
    Divider, Dot, FusedGlass, Icon, LiftShadow, LiquidPiece, Panel, PieceOwners, Pointer, Shadow,
    Text, TextCursor, Thumbnail,
};

/// Botones que deben verse por encima de una miniatura.
#[derive(Debug, Clone, PartialEq)]
pub struct Controls {
    pub panel: Panel,
    pub icons: Vec<Icon>,
}

/// Panel flotante sobre la escena principal.
/// Orden de pintado: panel, píldora, punta, resaltado, líneas, puntos, textos, iconos.
#[derive(Debug, Clone, PartialEq)]
pub struct Overlay {
    pub panel: Panel,
    /// Sombra suave bajo el fondo, con su forma redondeada. Hoy nadie la pide;
    /// existe para que cualquier panel pueda pedirla igual que las piezas.
    pub panel_shadow: Option<Shadow>,
    /// Piezas de cristal separadas (cápsulas y círculos) sobre el panel.
    pub tiles: Vec<Panel>,
    /// Piezas marcadas como gotas "Liquid Glass": índice en `tiles` y de
    /// dónde toman su fondo. Vacío sin gotas.
    pub liquid: Vec<LiquidPiece>,
    /// Grupos de piezas que se pintan como un solo cristal fundido, con sus
    /// contornos ya calculados. Vacío sin fusión.
    pub fused: Vec<FusedGlass>,
    /// Sombra suave bajo cada pieza (`tiles`), con su forma redondeada.
    /// La piden el buscador y el Centro de control; el resto vale `None`.
    pub tile_shadow: Option<Shadow>,
    /// Sombra distinta para la pieza levantada del Centro de control: solo
    /// vale para la pieza cuyo cristal tiene exactamente estos límites.
    pub lift_shadow: Option<LiftShadow>,
    /// Fondo de la píldora segmentada de navegación, sobre el panel.
    /// Su hover va en `highlight`.
    pub pill: Option<Panel>,
    pub highlight: Option<Panel>,
    /// Rectángulos planos (tinte y borde, sin cristal) sobre el panel: barras
    /// de deslizadores y tarjetas. Se pintan tras el resaltado.
    pub flat_panels: Vec<Panel>,
    pub dividers: Vec<Divider>,
    /// Cursores tras un texto: la plataforma mide ese texto y los coloca.
    pub cursors: Vec<TextCursor>,
    /// Se dibujan debajo de los textos.
    pub dots: Vec<Dot>,
    pub pointer: Option<Pointer>,
    pub texts: Vec<Text>,
    /// Iconos sobre el resaltado, junto a los textos (el chevrón del menú).
    pub icons: Vec<Icon>,
    /// Dueño explícito de cada plano, texto e icono, por pieza (`tiles`).
    /// Vacío o más corto usa la posición como hoy; solo el Centro de
    /// control lo rellena para que la pieza levantada quede entera encima.
    pub owners: PieceOwners,
    pub thumbnails: Vec<Thumbnail>,
    /// La plataforma los pone en una capa propia, sobre las miniaturas.
    pub controls: Option<Controls>,
    /// Cuánto se ve el panel, de 0 (oculto) a 1 (reposo).
    /// El menú siempre vale 1.
    pub opacity: f32,
    /// Escala del panel, con origen en `origin`. Los paneles animados
    /// crecen desde el icono; el menú siempre vale 1.
    pub scale: f32,
    /// Punto que queda fijo al escalar, en unidades lógicas
    /// (centro inferior del panel, sobre el icono).
    pub origin: (f32, f32),
}
