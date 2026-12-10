//! Colores base. Es el ÚNICO lugar de Dokka con valores de color.

use dokka_scene::Color;

pub(crate) const fn white(alpha: u8) -> Color {
    Color::rgba(255, 255, 255, alpha)
}

pub(crate) const SNOW: Color = Color::rgba(250, 250, 250, 255);
pub(crate) const INK: Color = Color::rgba(30, 32, 36, 255);
pub(crate) const CHARCOAL: Color = Color::rgba(40, 40, 44, 255);
pub(crate) const MIST: Color = Color::rgba(236, 240, 236, 170);
pub(crate) const MIST_STRONG: Color = Color::rgba(240, 244, 240, 105);
/// Tinte de las piezas separadas (buscador y Centro de control): mismo tono
/// neutro claro que `MIST`. Punto medio: deja ver el fondo y mantiene el
/// texto `INK` legible (cerca de 4,5:1) incluso sobre negro.
/// Separado de `MIST` para no aclarar el calendario, las vistas previas
/// ni los menús de un solo cristal, que comparten ese velo.
pub(crate) const TRAY_TILE: Color = Color::rgba(236, 240, 236, 145);
/// Tinte de las piezas del Centro de control: mismo tono que `MIST_STRONG`,
/// apenas más translúcido.
/// Separado para no tocar los controles multimedia que usan ese velo.
pub(crate) const TRAY_TILE_TRANSLUCENT: Color = Color::rgba(240, 244, 240, 140);
/// Tinte neutro translúcido de la etiqueta flotante, como el resto de Dokka.
pub(crate) const TOOLTIP_TINT: Color = Color::rgba(232, 238, 232, 175);
/// Borde luminoso de la etiqueta flotante.
pub(crate) const TOOLTIP_BORDER: Color = Color::rgba(255, 255, 255, 160);

/// Tinte de gota "Liquid Glass" en reposo: blanco casi invisible.
pub(crate) const LIQUID_TINT_REST: Color = white(40);
/// Borde luminoso de la gota.
pub(crate) const LIQUID_BORDER: Color = white(220);

pub(crate) const RED: Color = Color::rgba(235, 70, 70, 255);
pub(crate) const ORANGE: Color = Color::rgba(250, 140, 40, 255);
pub(crate) const YELLOW: Color = Color::rgba(250, 200, 40, 255);
pub(crate) const GREEN: Color = Color::rgba(76, 201, 90, 255);
pub(crate) const TEAL: Color = Color::rgba(40, 200, 200, 255);
pub(crate) const BLUE: Color = Color::rgba(32, 150, 243, 255);
pub(crate) const SKY: Color = Color::rgba(188, 224, 252, 255);
pub(crate) const PURPLE: Color = Color::rgba(160, 90, 220, 255);
pub(crate) const PINK: Color = Color::rgba(240, 80, 130, 255);

pub(crate) const SILVER: Color = Color::rgba(226, 229, 234, 255);
pub(crate) const SILVER_SOFT: Color = Color::rgba(222, 226, 232, 235);
pub(crate) const STEEL: Color = Color::rgba(160, 166, 176, 255);
pub(crate) const STEEL_SOFT: Color = Color::rgba(150, 156, 168, 200);
pub(crate) const GRAY: Color = Color::rgba(140, 145, 155, 255);
/// Marco claro del iMac de la ficha: aluminio muy claro.
pub(crate) const IMAC_FRAME: Color = Color::rgba(231, 234, 239, 255);
/// Mentón bajo la pantalla del iMac: gris del original.
pub(crate) const IMAC_CHIN: Color = Color::rgba(212, 213, 215, 255);
/// Cuello del pie del iMac: tramo superior oscuro del degradado original.
pub(crate) const IMAC_NECK_TOP: Color = Color::rgba(160, 163, 170, 255);
/// Cuello del pie del iMac: tramo medio del degradado original.
pub(crate) const IMAC_NECK_MID: Color = Color::rgba(198, 199, 203, 255);
/// Cuello del pie del iMac: filete claro del degradado original.
pub(crate) const IMAC_NECK_LIGHT: Color = Color::rgba(255, 255, 255, 255);
/// Cuello del pie del iMac: borde inferior oscuro del degradado original.
pub(crate) const IMAC_NECK_EDGE: Color = Color::rgba(110, 113, 120, 255);
/// Pantalla del iMac: panel casi negro del original.
pub(crate) const IMAC_SCREEN: Color = Color::rgba(13, 13, 13, 255);
/// Aluminio del MacBook de la ficha: plateado claro.
pub(crate) const MACBOOK_BODY: Color = Color::rgba(226, 227, 228, 255);
/// Borde del MacBook: el mismo plateado, algo más oscuro.
pub(crate) const MACBOOK_FRAME: Color = Color::rgba(199, 200, 203, 255);
/// Pantalla del MacBook: casi negra.
pub(crate) const MACBOOK_SCREEN: Color = Color::rgba(13, 13, 13, 255);
/// Labio bajo la pantalla del MacBook y marcas bajo la base: gris del original.
pub(crate) const MACBOOK_LIP: Color = Color::rgba(38, 38, 38, 255);

/// Azul de selección tipo macOS para el menú.
pub(crate) const MACOS_BLUE: Color = Color::rgba(10, 100, 215, 255);

/// Fondo translúcido del menú del clic derecho, como el calendario.
pub(crate) const MENU_BACKGROUND: Color = Color::rgba(242, 242, 242, 175);
/// Borde sutil del menú del clic derecho.
pub(crate) const MENU_BORDER: Color = Color::rgba(0, 0, 0, 38);
/// Línea separadora del menú del clic derecho.
pub(crate) const MENU_SEPARATOR: Color = Color::rgba(0, 0, 0, 35);
/// Cristal del menú compacto, de la librería.
pub(crate) const DROPDOWN_LIGHT_BACKGROUND: Color = Color::rgba(255, 255, 255, 150);
/// Borde del menú compacto, de la librería.
pub(crate) const DROPDOWN_LIGHT_BORDER: Color = Color::rgba(0, 0, 0, 26);
/// Sombra del menú compacto, de la librería.
pub(crate) const DROPDOWN_SHADOW: Color = Color::rgba(0, 0, 0, 70);

/// Cápsula de navegación: gris muy claro.
pub(crate) const NAV_PILL_BACKGROUND: Color = Color::rgba(230, 232, 238, 235);
/// Borde fino y luminoso de la cápsula de navegación.
pub(crate) const NAV_PILL_BORDER: Color = white(180);
/// Línea vertical del centro de la píldora.
pub(crate) const NAV_PILL_DIVIDER: Color = Color::rgba(0, 0, 0, 35);
/// Chevrón no disponible de la píldora.
pub(crate) const NAV_PILL_ICON_DISABLED: Color = Color::rgba(30, 32, 36, 110);
/// Resaltado suave de la mitad bajo el cursor.
pub(crate) const NAV_PILL_HOVER: Color = Color::rgba(0, 0, 0, 25);

/// Fondo del Launchpad: velo negro muy leve que deja ver el escritorio.
pub(crate) const LAUNCHPAD_BACKGROUND: Color = Color::rgba(0, 0, 0, 50);
/// Baldosa clara donde apoya el glifo de cada app en el Launchpad.
pub(crate) const APP_TILE: Color = Color::rgba(231, 234, 239, 255);
/// Texto claro de los nombres bajo los iconos.
pub(crate) const LAUNCHPAD_TEXT: Color = Color::rgba(250, 250, 250, 255);
/// Resaltado suave detrás de la app bajo el cursor.
pub(crate) const LAUNCHPAD_HIGHLIGHT: Color = Color::rgba(255, 255, 255, 38);
/// Casilla de búsqueda: fondo claro apenas visible.
pub(crate) const LAUNCHPAD_SEARCH_BACKGROUND: Color = Color::rgba(255, 255, 255, 30);
/// Borde fino blanco translúcido de la casilla.
pub(crate) const LAUNCHPAD_SEARCH_BORDER: Color = Color::rgba(255, 255, 255, 110);
/// Texto y lupa de la casilla, claros para leerse sobre el fondo vivo.
pub(crate) const LAUNCHPAD_SEARCH_TEXT: Color = Color::rgba(255, 255, 255, 190);
/// Marcador "Buscar" junto al cursor: el mismo blanco, más tenue.
pub(crate) const LAUNCHPAD_SEARCH_PLACEHOLDER: Color = Color::rgba(255, 255, 255, 120);
/// Punto de la página actual: blanco.
pub(crate) const LAUNCHPAD_DOT_ACTIVE: Color = Color::rgba(255, 255, 255, 255);
/// Fondo claro de la ventana de Preferencias.
pub(crate) const SETTINGS_WINDOW: Color = Color::rgba(246, 246, 248, 255);
/// Barra lateral translúcida sobre la ventana.
pub(crate) const SETTINGS_SIDEBAR: Color = Color::rgba(232, 232, 238, 190);
/// Borde fino y luminoso del panel flotante de la barra lateral.
pub(crate) const SETTINGS_SIDEBAR_BORDER: Color = white(170);
/// Casilla de búsqueda: gris apenas visible.
pub(crate) const SETTINGS_SEARCH_BACKGROUND: Color = Color::rgba(0, 0, 0, 18);
/// Borde fino de la casilla de búsqueda.
pub(crate) const SETTINGS_SEARCH_BORDER: Color = Color::rgba(0, 0, 0, 30);
/// Resaltado suave al pasar sobre una fila.
pub(crate) const SETTINGS_HOVER: Color = Color::rgba(0, 0, 0, 22);
/// Tarjeta gris muy suave del contenido, todavía sin ajustes.
pub(crate) const SETTINGS_CARD: Color = Color::rgba(0, 0, 0, 12);
/// Línea bajo la cabecera del contenido.
pub(crate) const SETTINGS_DIVIDER: Color = Color::rgba(0, 0, 0, 28);
/// Pista apagada del interruptor Tahoe.
pub(crate) const SETTINGS_SWITCH_OFF: Color = Color::rgba(0, 0, 0, 40);
/// Pista encendida del interruptor Tahoe: azul de selección.
pub(crate) const SETTINGS_SWITCH_ON: Color = Color::rgba(0, 122, 255, 255);
/// Tirador blanco del interruptor.
pub(crate) const SETTINGS_SWITCH_KNOB: Color = Color::rgba(255, 255, 255, 255);
/// Sombra negra bajo el tirador en lente, a plena hinchazón.
pub(crate) const SETTINGS_SWITCH_LIFT_SHADOW: Color = Color::rgba(0, 0, 0, 60);
/// Barra de fondo del deslizador de Preferencias.
pub(crate) const SETTINGS_SLIDER_TRACK: Color = Color::rgba(0, 0, 0, 30);
/// Relleno del deslizador cuando responde.
pub(crate) const SETTINGS_SLIDER_FILL: Color = Color::rgba(10, 100, 215, 255);
/// Relleno del deslizador cuando está atenuado.
pub(crate) const SETTINGS_SLIDER_MUTED: Color = Color::rgba(0, 0, 0, 30);
/// Marca del valor de fábrica en el deslizador: se ve sobre la pista y el relleno.
pub(crate) const SETTINGS_SLIDER_TICK: Color = Color::rgba(0, 0, 0, 110);
/// Cápsula gris del segmentado de posición.
pub(crate) const SETTINGS_SEGMENT_TRACK: Color = Color::rgba(0, 0, 0, 30);
/// Pastilla blanca del segmento elegido.
pub(crate) const SETTINGS_SEGMENT_SELECTED: Color = Color::rgba(255, 255, 255, 255);
/// Semáforos apagados cuando Preferencias no es la ventana activa.
pub(crate) const SETTINGS_TRAFFIC_INACTIVE: Color = Color::rgba(206, 206, 210, 255);
/// Símbolo oscuro sobre el semáforo rojo al pasar el cursor.
pub(crate) const TRAFFIC_CLOSE_SYMBOL: Color = Color::rgba(0, 0, 0, 153);
/// Símbolo oscuro sobre el semáforo amarillo al pasar el cursor.
pub(crate) const TRAFFIC_MINIMIZE_SYMBOL: Color = Color::rgba(0, 0, 0, 153);
/// Símbolo oscuro sobre el semáforo verde al pasar el cursor.
pub(crate) const TRAFFIC_ZOOM_SYMBOL: Color = Color::rgba(0, 0, 0, 153);
/// Puntos de las demás páginas.
pub(crate) const LAUNCHPAD_DOT_INACTIVE: Color = Color::rgba(255, 255, 255, 110);

/// Velo oscuro muy suave de la barra superior: el texto blanco se lee sobre
/// cualquier fondo, como en macOS Tahoe.
pub(crate) const MENUBAR_VEIL: Color = Color::rgba(0, 0, 0, 55);

/// Paneles de la barra superior: piezas sobre el mismo cristal claro del dock.
pub(crate) const TRAY_CLEAR: Color = Color::rgba(0, 0, 0, 0);
/// Texto atenuado sobre el cristal: mismo tono que `INK`, casi pleno para
/// que se lea sobre fondos oscuros.
pub(crate) const TRAY_SECONDARY: Color = Color::rgba(30, 32, 36, 220);
pub(crate) const TRAY_TRACK: Color = Color::rgba(0, 0, 0, 40);
pub(crate) const TRAY_CIRCLE: Color = Color::rgba(0, 0, 0, 22);
/// Línea fina entre secciones de un menú.
pub(crate) const TRAY_SEPARATOR: Color = Color::rgba(0, 0, 0, 28);
/// Verde de la batería cargando o por encima del 20%: #1f8a3b.
/// Separado de `GREEN` e `INSTALLER_GREEN` porque es el verde de sistema
/// de la maqueta, más oscuro que esos.
pub(crate) const BATTERY_GREEN: Color = Color::rgba(31, 138, 59, 255);
/// Pista del anillo de batería: negro al 10%.
pub(crate) const BATTERY_TRACK: Color = Color::rgba(0, 0, 0, 26);
/// Número del volumen dentro del relleno blanco: gris oscuro.
pub(crate) const TRAY_PERCENT: Color = Color::rgba(30, 32, 36, 170);
/// Panel de batería: azul del modo elegido y los dos tonos de su número.
pub(crate) const BATTERY_MODE_BLUE: Color = Color::rgba(10, 132, 255, 255);
pub(crate) const BATTERY_NUMBER_LIGHT: Color = white(255);
pub(crate) const BATTERY_NUMBER_DARK: Color = Color::rgba(20, 20, 24, 255);

/// Días vecinos del calendario (mes anterior y siguiente): mismo tono
/// que el texto, atenuado para distinguirse sin perder legibilidad.
/// Separado de `TRAY_SECONDARY` para poder ajustarlo sin tocar la barra.
pub(crate) const PANEL_ADJACENT_TEXT: Color = Color::rgba(30, 32, 36, 150);

/// Relleno claro de la línea del dock oculto: se lee sobre fondos claros
/// y oscuros; el borde oscuro la recorta sobre lo claro.
pub(crate) const HOME_LINE_FILL: Color = Color::rgba(248, 248, 250, 140);
/// Borde fino y oscuro de la línea: la separa del fondo claro.
pub(crate) const HOME_LINE_BORDER: Color = Color::rgba(0, 0, 0, 90);
/// Sombra negra suave bajo las piezas del buscador: se distingue sobre
/// fondos claros sin teñir el cristal (opacidad ~30%).
pub(crate) const SHADOW: Color = Color::rgba(0, 0, 0, 77);

/// Texto oscuro del instalador, casi negro cálido.
pub(crate) const INSTALLER_TEXT: Color = Color::rgba(29, 29, 31, 255);
/// Texto secundario del instalador, gris cálido.
pub(crate) const INSTALLER_SECONDARY: Color = Color::rgba(92, 84, 77, 255);
/// Azul del botón principal del instalador.
pub(crate) const INSTALLER_BLUE: Color = Color::rgba(0, 113, 227, 255);
/// Azul del botón al pasar el cursor: algo más claro.
pub(crate) const INSTALLER_BLUE_HOVER: Color = Color::rgba(28, 133, 235, 255);
/// Azul del botón al pulsar: algo más oscuro.
pub(crate) const INSTALLER_BLUE_PRESSED: Color = Color::rgba(0, 95, 195, 255);
/// Rojo del botón de desinstalar.
pub(crate) const INSTALLER_RED: Color = Color::rgba(196, 38, 29, 255);
/// Rojo al pasar el cursor.
pub(crate) const INSTALLER_RED_HOVER: Color = Color::rgba(212, 58, 48, 255);
/// Rojo al pulsar.
pub(crate) const INSTALLER_RED_PRESSED: Color = Color::rgba(168, 30, 24, 255);
/// Verde del interruptor encendido del instalador.
pub(crate) const INSTALLER_GREEN: Color = Color::rgba(48, 190, 80, 255);
/// Crema de respaldo si la foto de fondo no se puede decodificar.
pub(crate) const INSTALLER_FALLBACK: Color = Color::rgba(245, 236, 220, 255);
/// Tarjeta translúcida de opciones, blanca suave.
pub(crate) const INSTALLER_CARD: Color = Color::rgba(255, 255, 255, 150);
/// Borde fino y luminoso de la tarjeta.
pub(crate) const INSTALLER_CARD_BORDER: Color = white(130);
/// Botón redondo translúcido de cerrar y volver.
pub(crate) const INSTALLER_CLOSE: Color = Color::rgba(255, 255, 255, 110);
/// Borde del botón redondo.
pub(crate) const INSTALLER_CLOSE_BORDER: Color = white(140);

/// Fondo de la ventana de actualización: blanco, como su tarjeta.
pub(crate) const UPDATE_WINDOW: Color = white(255);
/// Borde fino de la ventana blanca.
pub(crate) const UPDATE_WINDOW_BORDER: Color = Color::rgba(0, 0, 0, 26);
/// Borde fino de la tarjeta blanca de novedades.
pub(crate) const UPDATE_CARD_BORDER: Color = Color::rgba(0, 0, 0, 28);
/// Texto secundario de la ventana (subtítulos y avisos).
pub(crate) const UPDATE_SECONDARY: Color = Color::rgba(85, 88, 95, 255);
/// Botón secundario gris ("Más tarde", "Cancelar", "Cerrar").
pub(crate) const UPDATE_MUTED: Color = Color::rgba(0, 0, 0, 20);
/// Botón secundario al pasar el cursor.
pub(crate) const UPDATE_MUTED_HOVER: Color = Color::rgba(0, 0, 0, 34);
/// Botón secundario al pulsar.
pub(crate) const UPDATE_MUTED_PRESSED: Color = Color::rgba(0, 0, 0, 50);
/// Pista de la barra de descarga.
pub(crate) const UPDATE_TRACK: Color = Color::rgba(0, 0, 0, 26);
/// Azulejo azul de la app: punto medio del degradado de la maqueta.
pub(crate) const UPDATE_APP: Color = Color::rgba(42, 123, 223, 255);
/// Fondo de la etiqueta "Versión de prueba".
pub(crate) const UPDATE_TEST_BG: Color = Color::rgba(255, 231, 204, 255);
/// Texto de la etiqueta "Versión de prueba".
pub(crate) const UPDATE_TEST_FG: Color = Color::rgba(122, 61, 0, 255);
