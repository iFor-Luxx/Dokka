# dokka-theme

**Hace:** reúne todos los estilos. Cambiar un valor aquí lo cambia en todo Dokka.

- `palette.rs`: colores base. Único lugar con valores de color. `PANEL_ADJACENT_TEXT`
  es el texto atenuado de los días vecinos del calendario. `HOME_LINE_FILL`
  con `HOME_LINE_BORDER` dibujan la línea del dock oculto sobre fondos
  claros y oscuros. `SHADOW` es la sombra negra suave del buscador y de
  Preferencias (negro ~30%, desenfoque ~30, caída de 8). `TRAY_TILE` y
  `TRAY_TILE_TRANSLUCENT` comparten el tono neutro de `MIST` y `MIST_STRONG` con
  menos alfa para las piezas Liquid Glass, sin aclarar el resto de paneles. `DRAG_DROP_FILL` y `DRAG_DROP_BORDER` son el relleno suave y los puntos claros del hueco de destino al arrastrar (`TrayColors.drop_fill` y `drop_border`).
- `palette.rs`: `BATTERY_GREEN` (#1f8a3b) y `BATTERY_TRACK` (negro al 10%) para la batería; el rojo de nivel bajo reutiliza `INSTALLER_RED` (#c4261d). El punto naranja de actualización reutiliza `ORANGE` (#fa8c28, el de la maqueta) mediante `TrayColors.update_dot`: no se añadió ningún color.
- `theme.rs`: para qué se usa cada color. `PanelColors` (`theme.panel`: fondo,
  borde, texto, texto atenuado de los días vecinos y resaltado de hoy), `MenuColors` (`theme.menu`), `MenubarColors`
  (`theme.menubar`: mismo cristal del dock, texto y hover suave del icono), `TooltipColors`
  (`theme.tooltip`), `LaunchpadColors` (`theme.launchpad`: fondo, texto, resaltado, casilla de
  búsqueda, puntos de página y baldosa de los iconos), `NavPillColors`
  (`theme.nav_pill`: cápsula, borde, chevrones, divisor y hover de la píldora de
  navegación) y `SettingsColors`
  (`theme.settings`: ventana, barra, casilla, selección y hover de filas, título, tarjeta,
  cuadrados de color, semáforos con sus símbolos oscuros de hover, su gris sin foco y
  `TrayColors` (`theme.tray`: cristal ahumado de la barra, texto blanco, pista,
  relleno, hover, tinte translúcido propio del Centro de control y punto
  naranja del aviso de actualización).
- `themes/`: un archivo por tema (hoy solo `light`).
- `measures/settings.rs`: ventana de Preferencias (contenido de 760 × 720 en una
  ventana exterior mayor con el aire de la sombra por cada lado, sombra con su
  desenfoque y caída, barra de 260, semáforos con
  glifos Lucide de 10, filas, búsqueda con cursor y límite, cabecera con su píldora de
  72 × 34, tarjetas de contenido con filas de 44 (56 la del deslizador, con
  "Pequeño" y "Grande" en 11 bajo la barra), interruptor de 40 × 22 con
  tirador en cápsula de 24 × 18, deslizador de 168 con pista fina de 4,
  marca de fábrica de 2 × 10 y tirador en cápsula de 22 × 15 con borde fino,
  y segmentado de 204 × 28 con aire interior de 2 y texto de 12, agarre de 16
  con aire de 8 al nombre, umbral de arrastre de 4, resaltado de radio 8 y
  ayuda de 12 bajo la tarjeta, tarjeta
  "Próximamente" y apartado de actualización (tarjeta de estado de 64 con
  píldora "Ver" de 88 × 32 y radio 16, filas de hábitos de 56 en dos líneas
  de 13/12, fila "Buscar ahora" de 44 y su nota)), franja de la cabecera (del borde superior a 96 solo en
  la zona de contenido, desenfoque de 24 e intensidad plena a los 32 de
  desplazamiento), con funciones para filas,
  título, tarjetas y franja. `measures/control_gallery.rs` para la galería del modo
  editar (ventana de 760 × 900 con radio 26 que se encoge en pantallas bajas,
  columna de 245, casilla de 36 con lupa a 16 y cursor, filas de 44 con
  cuadrito de 28 y radio 8, títulos de sección en 12, nombres en 12/14, pie
  fijo de 88 con aviso en 13 y botón "Aceptar" de 120 × 36 con radio 18,
  sombra suave con su aire, paso de rueda de 48 y colocación centrada sin
  tapar el centro, con radios concéntricos). `measures/updates.rs` para la ventana
  blanca de actualización (contenido de 560 × 480 con radio 26 en una ventana
  exterior mayor con el aire de la sombra por cada lado —la API de la isla usa
  esas coordenadas exteriores—, semáforos de 12 donde solo el rojo responde,
  cabecera con azulejo de 68, tarjeta de novedades de radio 10 con una línea
  por novedad recortada, pie de 74 con aviso y botones fijos de 176 y 140, y
  estados centrados con insignia de 96 u 88 y barra de 320). `SettingsColors` trae además interruptor encendido y
  apagado con su tirador y barra, relleno, marca y atenuado del deslizador,
  con cápsula y pastilla del segmentado, con ocho
  cuadrados de color (el nuevo de la barra superior en rosa) y el rojo del
  botón de desinstalar (`danger`, el mismo del instalador), `UpdateColors`
  (`theme.updates`: ventana y tarjeta blancas con sus bordes finos, texto,
  secundario, azul principal con sus pasos, gris del secundario con los suyos,
  pista de la barra, azulejo azul con su tinta blanca, fondo y texto de la
  etiqueta de prueba, verde de "al día", rojo de error y semáforos —rojo que
  cierra con su X, amarillo y verde apagados—).
- `typography.rs`: fuente y tamaños.
- `measures/`: medidas visuales (`menu.rs` para el menú del clic derecho, con sus glifos Lucide
  a 20; `tray_glass.rs` para los paneles de la barra estilo Tahoe (piezas de
  cristal separadas de 320 de ancho con hueco de 10, aire de 12, resaltado con margen de 6
  e inset de 10 y radio concéntrico de 10, cápsula de 60
  con círculo de 38, barra de 6 y títulos de 13/12); `control_center.rs` para
  la rejilla del Centro de control (celda de 66, hueco de 12,
  cápsula doble de 144 × 66 con círculo de 42 y textos en 12/11 recortados
  a 12 con "…" (la música sigue en 16), música de 144 × 144,
  Sonido de 300 × 68 y Pantalla igual; cada pieza se dibuja según su
  rectángulo real (en 1x1 solo el círculo con su icono, en 2x1 textos al
  lado sin botones ni icono derecho si no caben, en Large carátula de 72
  con textos en medio y botones a la derecha; umbral de textos de 100 y
  pista mínima de 96 para el icono derecho (los seis interruptores reutilizan
  estas medidas y colores: círculo activo azul con icono blanco si encendido,
  gris suave con icono oscuro si apagado, icono atenuado si no disponible;
  sin valores nuevos en `palette.rs`); el alto lo calcula el reparto según
  los visibles, la inactividad antes de cerrar solo el centro
  (`IDLE_CLOSE_SECONDS` = 6 s, salida en bloque con `DISMISS_STAGGER_SECONDS`,
   `DISMISS_PIECE_SECONDS`, `DISMISS_END_SCALE` y tope `DISMISS_TOTAL_SECONDS`)
   y tope `DISMISS_TOTAL_SECONDS`) y sombra suave bajo cada pieza
  (desenfoque 10 y caída 2, que caben en el aire exterior de 12; más la
  burbuja de editar (hueco de 12, 168 × 28 con texto en 12) y el botón "−"
  (22 con línea de 10 × 2 en la esquina de cada pieza) y el arrastre (pieza crecida un 8% con sombra marcada de 24/8 y hueco punteado con puntos de 4 a paso 10)); `measures/control_menu.rs` coloca el menú de pieza junto al cursor sin salirse (desplazamiento de 4 y aire de 8 al borde; reutiliza el cristal y los colores de `menu`, sin colores nuevos); `menubar.rs` para la barra superior (franja de 30, icono a 20, hueco del
  reloj, menú colgando con su separación y ventana de 560 para que quepa el
  centro con brillo y burbuja (524) además del calendario de 6 semanas;
  la reserva de la franja no cambia); `tooltip.rs` para la
  etiqueta en forma de píldora (alto reservado sobre el icono y ancho reservado
  al lado para el texto más largo, con su relleno y punta); `search.rs` para el buscador Spotlight de Tahoe (panel de 560, casilla al ~22% del alto con subida en pantallas bajas,
  cápsula de 52 con lupa a 20 y cursor, tarjeta de resultados con hasta 7 filas de 44
  con icono de 28, resaltado redondeado concéntrico, "Sin resultados" y sombra
  suave bajo ambas piezas (desenfoque, bajada y aire en `search.rs`); `launchpad.rs` para la cuadrícula proporcional a la pantalla, la
  baldosa de los iconos, la casilla de búsqueda (lupa a la izquierda, cursor y marcador
  tenue), el mensaje de vacío, el aro del punto actual, los tiempos de las páginas y del zoom y su
  desenfoque máximo (`ZOOM_BLUR_MAX`); `dock.rs`: margen al borde (8 como abajo;
  0 con auto-ocultado y una app ocupando para que el píxel 0 siga dentro),
línea de 280 × 10 a 10 del borde con toque de 320 × 24 desde el borde
y banda de retorno del borde a la barra, espera de 0,4 s
y deslizamiento de 0,25/0,18 s;
`popup.rs`: reserva 420 sobre el dock, animación de paneles,
  píldora del calendario de 64 × 28 y glifos de la música y los botones de cerrar/fijar, a 20;
  `music_panel.rs`: cristal único de música Tahoe de 320 × 138, carátula cuadrada de 56
  con radio concéntrico (exterior menos separación), título y artista recortados y
  "Nada en reproducción" con controles atenuados, glifos Lucide blancos a 28;
  `nav_pill.rs`: chevrones a 20, radio igual a la mitad del alto y línea central de medio alto; `background.rs` para el segundo plano (320 de ancho, título, filas de 34 con círculo de 26 e icono de 16, hasta diez filas y mensaje de vacío); `volume.rs` para el sonido (320 de ancho, título con porcentaje, barra fina con tirador, sección "Salida" con hasta seis filas de 34 con marca, silenciar y ajustes); `menubar_tray.rs` para la fila (34 por icono, 44 el centro, 46 idioma y batería con porcentaje con su aire y separación); `battery_panel.rs` para la batería (320 de ancho, título, rejilla de tres columnas con anillo de 64 y grosor de 6 más dos líneas, o filas de 52 con círculo de 34, con alturas por estilo y aparatos); `update_card.rs` para el aviso de actualización (icono de 34 a la izquierda de la fila con punto naranja de 7, tarjeta clara de 360 × 136 con radio de 26 y aire de 16, insignia azul de 52 con glifo de 32, título a 13 en negrita y descripción en dos líneas a 13, dos botones grises de 32 con radio concéntrico de 10 y resaltado al pasar).

**No hace:** no dibuja ni contiene lógica. Todavía no se puede cambiar de tema con Dokka abierto.
