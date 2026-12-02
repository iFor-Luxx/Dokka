# dokka-components

**Hace:** componentes reutilizables de interfaz: desenfoque progresivo estilo macOS (`gradual_blur`:
dada la zona, el borde donde es fuerte, el color de fondo y la intensidad), etiqueta flotante de cristal (`tooltip`,
con `tooltip_side` al lado hacia dentro para docks laterales),
fondo de paneles (`popup_panel`, con `place_after`/`place_before` laterales), calendario con su píldora de navegación (`calendar_panel`:
mes ya calculado con los días del mes anterior, tamaño fijo de 6 filas,
píldora y paso entre meses compartidos por
el dock y en la barra, con el mismo cristal claro;
dibuja siempre 42 números con los vecinos atenuados), píldora
segmentada (`nav_pill`: cápsula con dos chevrones Lucide y línea central, a partir
de su rectángulo, qué lados están disponibles y el hover; sin saber qué navega),
vistas previas con botones redondos de cerrar y fijar, menú del clic derecho
(`menu_panel`: tamaño, `Overlay` y fila bajo un punto, con iconos Lucide de marca elegida y del chevrón,
`menu_overlay_side` de punta lateral y submenú sin punta; sin significado), cuadrícula de apps (`app_grid`: 7 columnas que empiezan arriba, iconos,
textos recortados con "…", mensaje de vacío centrado, resaltado y app bajo un punto), casilla de búsqueda (`search_field`:
panel nítido, lupa Lucide reutilizable siempre a la izquierda, texto escrito a la izquierda y
marcador "Buscar" también a la izquierda (tenue junto al cursor si hay foco), cursor vertical como
línea de ancho cero cuando está oculto para no reconstruir capas al parpadear, y si un punto cae dentro;
con variantes `_at` de sitio fijo para la barra de Preferencias y variantes `settings_*` con
búsqueda, foco y cursor para su filtrado, sin tocar el aspecto del Launchpad) y puntos de página
(`page_dots`: punto actual en blanco con aro claro algo mayor). Los `Overlay` salen con escala 1; la isla les pone la animación.
Semáforos de la ventana (`window_controls`: cada botón es un icono con su
círculo rojo, amarillo o verde —gris sin foco— y su símbolo Lucide oscuro al
pasar el cursor, y botón bajo un punto)
y filas de la barra de Preferencias (`settings_list`: fondo translúcido, casilla, cuadrados de color
con glifo blanco, nombres, selección azul, hover suave, fila bajo un punto y variantes
`filtered_*` que listan seguidas las coincidentes con "Sin resultados" si no hay ninguna)
y cristal único de música Tahoe (`music_panel`: carátula cuadrada con la foto
real en píxeles cuando hay (marcador si no), título y artista recortados
con "…", controles grandes de anterior, pausa/reproducir y siguiente con los glifos Lucide
en blanco, "Nada en reproducción" con controles atenuados sin responder al golpe; con y sin
canción entrega los mismos textos e iconos),
panel de volumen (`volume_panel`: título con porcentaje a la derecha en texto
secundario, barra fina del componente `slider` con tirador en cápsula entre
dos altavoces —atenuados con silencio—, sección "Salida" con las salidas
activas si hay, botón de silencio, separador y fila de ajustes), panel de red (`network_panel`: menú Tahoe con título, cápsula de estado
con círculo, nombre, tipo e internet y ajustes en su zona propia), lista de
idiomas (`language_panel`: menú Tahoe con título, cápsulas con círculo y
"Activa", resaltado suave y ajustes aparte, sin marca),
centro de control (`control_center_panel`: rejilla de cuatro columnas que reparte
los controles visibles en el orden elegido al primer hueco libre —con valores
de fábrica Red y Preferencias 2x1, Música 2x2, Pantalla y Sonido 4x1, el resto
1x1— con las mismas celda, hueco y aire, más los seis interruptores (modo oscuro, Bluetooth, avión, ahorro, no molestar y despierto: en 1x1 círculo con icono y en 2x1 cápsula con título y estado "Activado" / "Desactivado" / "No disponible"; encendido en azul con icono blanco, apagado en gris suave y no disponible atenuado; el golpe `Toggle` lleva su interruptor y el botón de música pasa a `MusicToggle`); con nada cambiado cae donde caía;
lo oculto no se dibuja ni responde y el alto se recalcula; Pantalla solo con brillo DDC;
burbuja de cristal "Editar controles" centrada bajo la rejilla (solo sin
editar) y modo editar con botón "−" redondo (rectángulo plano, no texto) en
la esquina superior izquierda de cada pieza visible, sin acción en el resto:
el alto suma rejilla más hueco y burbuja y cabe en la ventana de 560): Red con dos círculos blancos,
arrastre con `ControlDrag` en las props, `drop_target` ante qué pieza cae y escena con hueco punteado más la pieza levantada sobre el cursor; cada pieza se dibuja según su rectángulo real (en 1x1 solo el círculo con su icono centrado, el Reloj en 2x1 añade su etiqueta al lado, la música en 2x1 lleva carátula con título y artista sin botones y en 4x2 carátula mayor con textos en medio y botones a la derecha, Pantalla y Sonido en 2x1 llevan pista más corta sin icono derecho si no cabe); música mediana de dos por dos con textos recortados a 16, Preferencias con dos círculos
y textos de cápsula en 12/11 recortados a 12 con "…", Pantalla si hay,
Sonido y cuatro círculos; fondo invisible sin cristal y piezas en cristal
translúcido con sombra suave bajo cada pieza, por zonas: `capsules`, `music`, `circles`, `slider`, `brightness`; el Sonido
y la Pantalla usan el componente `slider`, no dibujan el suyo; `control_item_at`
(`piece_at.rs`) dice qué pieza visible hay bajo un punto con la misma rejilla del reparto, para el menú de clic derecho) y buscador Spotlight
de Tahoe (`search_panel`: cápsula grande con lupa y texto más tarjeta de
resultados con icono, hasta siete nombres, resaltado redondeado concéntrico,
sombra suave bajo ambas piezas, "Sin resultados" y `filter_search_order` con tildes ignoradas) y segundo plano
(`background_panel`: cristal único Tahoe con título, hasta diez filas con círculo
suave, icono real en píxeles y nombre recortado, "Sin apps en segundo plano",
capas constantes y golpe por fila),
interruptor (`switch`: pista redondeada de 40 × 22 con tirador alargado en
cápsula blanca de 24 × 18, encendido o apagado según el tema, sin saber qué
ajusta) y grupo de filas de ajustes (`settings_group`: tarjeta clara con
filas de alto variable separadas por líneas finas con aire a ambos lados,
etiqueta a la izquierda y control a la derecha, sin saber qué ajusta cada
fila; da la tarjeta, las líneas, las etiquetas y la geometría de cada fila
para que la isla coloque sus interruptores, deslizadores y segmentado) y deslizador
(`slider`: el único deslizador de Dokka —pista fina de 4 con tirador blanco
en cápsula alargada de 22 × 15 con borde fino, cuatro planos siempre—;
lo usan Preferencias (relleno desde la fábrica hasta el valor, con marca),
el volumen y el Sonido y la Pantalla del centro (relleno desde la izquierda,
sin marca); los paneles no dibujan el suyo) y segmentado (`segmented_control`:
cápsula gris de 204 × 28 con la opción elegida en pastilla blanca de radios
concéntricos y texto centrado por tercio, sin saber qué ajusta: la isla
traduce índices) y galería del modo editar (`control_gallery`: ventana de
cristal claro de 760 × 900 con radio 26 y sombra, centrada sin tapar el
centro y encogida en pantallas bajas; columna de 245 con casilla redondeada
de búsqueda con lupa y borde azul de foco más las categorías con cuadrito de
color, secciones con título gris y línea separadora, cada control dibujado
por la vista previa del centro al mismo tamaño con su nombre debajo —los del
centro atenuados—, y pie fijo con aviso y botón azul "Aceptar"; sin lógica:
categoría, búsqueda, desplazamientos, el golpe `GalleryHit` y el origen del
arrastre (`gallery_control_at`: el control quitado bajo el punto) los da el
componente y la isla decide) y panel de batería (`battery_panel`: cristal único Tahoe de 320 con título
"Batería", rejilla de tres columnas con anillo de 64 y porcentaje más tipo/"Cargando"/"Hace N min" o filas
con círculo de 34, nombre, porcentaje y batería; tamaño por estilo y aparatos, sin interacción) y tarjeta
de actualización (`update_card`: cristal claro de 360 × 136 con radio de 26,
insignia azul de 52 arriba a la izquierda centrada con los textos, título
en negrita a 13 ("Actualizar a Dokka X" o "Probar Dokka X"), descripción en
dos líneas a 13 y dos botones grises abajo del mismo ancho ("Más tarde" e
"Instalar"/"Probar", radio concéntrico de 10 con resaltado al pasar);
clic fuera de los botones no hace nada).

**No hace:** no conoce ninguna isla ni contiene lógica de negocio. No dibuja: describe qué dibujar.
