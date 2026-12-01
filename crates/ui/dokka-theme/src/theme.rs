//! Para qué se usa cada color. Un tema es un valor de `Theme`.

use dokka_scene::Color;

#[derive(Debug, Clone)]
pub struct Theme {
    pub dock: DockColors,
    pub menubar: MenubarColors,
    pub panel: PanelColors,
    pub tooltip: TooltipColors,
    pub media: MediaColors,
    pub menu: MenuColors,
    pub launchpad: LaunchpadColors,
    pub settings: SettingsColors,
    pub nav_pill: NavPillColors,
    pub tray: TrayColors,
    pub icons: IconColors,
    pub installer: InstallerColors,
    pub updates: UpdateColors,
}

#[derive(Debug, Clone, Copy)]
pub struct DockColors {
    pub background: Color,
    pub border: Color,
    pub placeholder: Color,
    pub divider: Color,
    pub running_dot: Color,
    /// Relleno claro de la línea cuando el dock está oculto.
    pub home_line: Color,
    /// Borde oscuro de la línea, que la recorta sobre fondos claros.
    pub home_line_border: Color,
}

/// Calendario y vistas previas.
#[derive(Debug, Clone, Copy)]
pub struct PanelColors {
    pub background: Color,
    pub border: Color,
    pub text: Color,
    /// Días vecinos del mes anterior y del siguiente: mismo tono que
    /// el texto, atenuado para distinguirse sin perder legibilidad.
    pub adjacent_text: Color,
    pub highlight: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct TooltipColors {
    pub tint: Color,
    pub border: Color,
    pub text: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct MediaColors {
    pub background: Color,
    pub border: Color,
    pub icon: Color,
}

/// Colores de la barra superior: mismo cristal claro del dock,
/// texto oscuro y resaltado suave detrás del icono.
#[derive(Debug, Clone, Copy)]
pub struct MenubarColors {
    pub background: Color,
    pub border: Color,
    pub text: Color,
    pub hover: Color,
}

/// Colores del menú del clic derecho.
#[derive(Debug, Clone, Copy)]
pub struct MenuColors {
    pub background: Color,
    pub border: Color,
    pub text: Color,
    pub highlighted_text: Color,
    pub highlight: Color,
    pub separator: Color,
}

/// Colores del Launchpad a pantalla completa.
#[derive(Debug, Clone, Copy)]
pub struct LaunchpadColors {
    pub background: Color,
    pub text: Color,
    pub highlight: Color,
    pub search_background: Color,
    pub search_border: Color,
    pub search_text: Color,
    /// Marcador "Buscar" tenue junto al cursor cuando la casilla está enfocada y vacía.
    pub search_placeholder: Color,
    pub dot_active: Color,
    pub dot_inactive: Color,
    /// Baldosa clara de los iconos uniformes.
    pub tile: Color,
}

/// Colores de la píldora segmentada de navegación (calendario y Preferencias).
#[derive(Debug, Clone, Copy)]
pub struct NavPillColors {
    pub background: Color,
    pub border: Color,
    pub icon: Color,
    pub icon_disabled: Color,
    pub divider: Color,
    pub hover: Color,
}

/// Paneles de la barra superior: un solo cristal ahumado con texto blanco.
#[derive(Debug, Clone, Copy)]
pub struct TrayColors {
    /// Fondo transparente que agrupa las piezas.
    pub clear: Color,
    pub tile: Color,
    pub tile_border: Color,
    /// Sombra negra suave bajo las piezas del buscador.
    pub shadow: Color,
    /// Tinte propio del Centro de control, apenas más translúcido que `tile`.
    pub tile_translucent: Color,
    pub text: Color,
    pub secondary: Color,
    pub track: Color,
    pub fill: Color,
    /// Círculo de un icono apagado y su icono.
    pub circle: Color,
    pub circle_icon: Color,
    /// Círculo activo (blanco con icono azul).
    pub circle_active: Color,
    pub circle_active_icon: Color,
    pub hover: Color,
    /// Cristal único oscuro de cada menú.
    pub panel: Color,
    /// Borde fino del cristal único, con filo claro.
    pub panel_border: Color,
    /// Línea fina entre secciones del cristal único.
    pub separator: Color,
    /// Número del volumen sobre el relleno blanco.
    pub percent: Color,
    /// Relleno del anillo y de la batería con carga o por encima del 20%.
    pub battery_ok: Color,
    /// Relleno con 20% o menos sin cargar: el mismo rojo del instalador.
    pub battery_low: Color,
    /// Pista del anillo de batería: negro al 10%.
    pub battery_track: Color,
    /// Punto sobre el icono de actualización pendiente: el naranja del tema.
    pub update_dot: Color,
}

/// Colores de la ventana de Preferencias en tema claro.
#[derive(Debug, Clone, Copy)]
pub struct SettingsColors {
    pub window: Color,
    pub window_border: Color,
    pub sidebar: Color,
    pub sidebar_border: Color,
    pub search_background: Color,
    pub search_border: Color,
    pub search_text: Color,
    pub search_icon: Color,
    pub row_text: Color,
    pub row_text_selected: Color,
    pub selection: Color,
    pub hover: Color,
    pub title: Color,
    pub nav: Color,
    pub divider: Color,
    pub card: Color,
    pub card_border: Color,
    pub card_text: Color,
    /// Pista encendida del interruptor.
    pub switch_on: Color,
    /// Pista apagada del interruptor.
    pub switch_off: Color,
    /// Tirador del interruptor.
    pub switch_knob: Color,
    /// Texto rojo del botón de desinstalar en Preferencias.
    pub danger: Color,
    /// Barra del deslizador.
    pub slider_track: Color,
    /// Relleno del deslizador cuando responde.
    pub slider_fill: Color,
    /// Relleno del deslizador cuando está atenuado.
    pub slider_muted: Color,
    /// Marca del valor de fábrica en el deslizador.
    pub slider_tick: Color,
    /// Cápsula gris del segmentado de posición.
    pub segment_track: Color,
    /// Pastilla blanca del segmento elegido.
    pub segment_selected: Color,
    /// Cuadrado de color de cada sección, en su orden.
    pub badge: [Color; 8],
    /// Semáforos rojo, amarillo y verde, en ese orden.
    pub traffic: [Color; 3],
    /// Símbolos oscuros sobre cada semáforo al pasar el cursor, en su orden.
    pub traffic_symbol: [Color; 3],
    /// Gris de los tres semáforos cuando la ventana no tiene el foco.
    pub traffic_inactive: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct IconColors {
    pub explorer_background: Color,
    pub folder_back: Color,
    pub folder_front: Color,
    pub launchpad_background: Color,
    pub launchpad_squares: [Color; 9],
    pub calendar_background: Color,
    pub calendar_month: Color,
    pub calendar_day: Color,
    pub clock_background: Color,
    pub clock_face: Color,
    pub clock_ink: Color,
    pub clock_second_hand: Color,
    pub trash_body: Color,
    pub trash_rim: Color,
    pub trash_rib: Color,
    pub trash_paper: Color,
    pub trash_waste: Color,
    /// Marco claro del iMac de la ficha.
    pub imac_frame: Color,
    /// Mentón gris bajo la pantalla del iMac.
    pub imac_chin: Color,
    /// Cuello del pie del iMac: tramo superior oscuro.
    pub imac_neck_top: Color,
    /// Cuello del pie del iMac: tramo medio.
    pub imac_neck_mid: Color,
    /// Cuello del pie del iMac: filete claro.
    pub imac_neck_light: Color,
    /// Cuello del pie del iMac: borde inferior oscuro.
    pub imac_neck_edge: Color,
    /// Pantalla del iMac.
    pub imac_screen: Color,
    /// Aluminio claro del MacBook de la ficha.
    pub macbook_body: Color,
    /// Borde más oscuro del MacBook.
    pub macbook_frame: Color,
    /// Pantalla del MacBook.
    pub macbook_screen: Color,
    /// Labio bajo la pantalla del MacBook y marcas bajo su base.
    pub macbook_lip: Color,
}

/// Colores de la ventana blanca de actualización.
#[derive(Debug, Clone, Copy)]
pub struct UpdateColors {
    /// Fondo de la ventana: blanco.
    pub window: Color,
    pub window_border: Color,
    pub text: Color,
    pub secondary: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    /// Botón secundario gris ("Más tarde", "Cancelar", "Cerrar").
    pub muted: Color,
    pub muted_hover: Color,
    pub muted_pressed: Color,
    /// Tarjeta blanca de las novedades.
    pub card: Color,
    pub card_border: Color,
    /// Pista de la barra de descarga.
    pub bar_track: Color,
    /// Azulejo azul de la app y su dibujo blanco.
    pub app: Color,
    pub app_ink: Color,
    /// Etiqueta "Versión de prueba".
    pub test_bg: Color,
    pub test_fg: Color,
    /// Círculo de "al día".
    pub ok: Color,
    /// Círculo de error.
    pub danger: Color,
    /// Semáforo rojo que cierra.
    pub traffic_close: Color,
    /// Semáforos amarillo y verde, apagados.
    pub traffic_idle: Color,
    /// X oscura sobre el rojo al pasar el cursor.
    pub traffic_symbol: Color,
}

/// Colores de la ventana del instalador propio, estilo iPhone.
#[derive(Debug, Clone, Copy)]
pub struct InstallerColors {
    pub text: Color,
    pub secondary: Color,
    pub accent: Color,
    pub accent_hover: Color,
    pub accent_pressed: Color,
    pub danger: Color,
    pub danger_hover: Color,
    pub danger_pressed: Color,
    pub switch_on: Color,
    pub switch_off: Color,
    pub switch_knob: Color,
    pub card: Color,
    pub card_border: Color,
    /// Crema de respaldo si la foto no se puede decodificar.
    pub fallback: Color,
    pub close: Color,
    pub close_border: Color,
}
