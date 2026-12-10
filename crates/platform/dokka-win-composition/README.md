# dokka-win-composition

**Hace:** dibuja una `Scene` (cristal, paneles extra, iconos, puntos, separador, cursor tras un texto medido, textos sueltos, resaltado,
piezas levantadas con sombra y cristal (`lens_layer`: sombra, desenfoque del fondo, tinte, brillo y filo sobre el contenido y bajo la franja; la piden Preferencias y el volumen, falla sola) y
etiquetas) y coloca las miniaturas en vivo de Windows (DWM). La lista recortada
(`Scene.clipped`, como las apps del volumen: `clipped_layers`, contenedor con
recorte a `area` encima del `overlay` y debajo de las gotas; por fotograma solo
cambian área, geometría, tinte y tamaño, y `matches` solo exige la misma
cantidad; si falla, solo ella se pierde) pinta planos, textos e iconos ya
recortados. Solo repinta un icono cuando cambia
su imagen y solo cambia el pincel de un punto cuando cambia su color. Un fondo con tinte y borde
transparentes (centro de control y buscador) no crea cristal ni se ve: `matches` lo distingue
del resto. La etiqueta es una píldora de cristal con punta redondeada de la misma pieza: reutiliza
sus capas al moverse entre iconos y solo repinta el texto si cambia (abajo como hoy;
a los lados la punta señala al icono). La punta del menú nace en el borde hacia
el dock (abajo, izquierda o derecha). En el overlay pinta en orden
panel, piezas, píldora, punta, resaltado, líneas, puntos, textos e iconos; las piezas
(`tiles`: Centro de control y buscador) usan `PanelLayer::add_tile`, con filo de luz
en diagonal en el trazo (`tile_brushes::edge_brush`) y brillo suave en la parte alta
(`tile_brushes::sheen_brush`), ambos en `MappingMode::Relative` para seguir al tamaño
sin reconstruir; las fusiones (`Overlay.fused`) se pintan una vez como un solo
cristal (`fluid_layer.rs`: cristal, tinte, brillo, filo y sombra comparten el
contorno D2D y por fotograma solo cambian la geometría, el tinte y el tamaño;
sus piezas se ocultan sueltas pero su contenido sigue visible); el texto se repinta si cambia su contenido,
estilo, color o alineación (izquierda o centro). Cada pieza lleva lo suyo en su
mismo contenedor (`overlay_dismiss.rs`: lo que cae dentro de una pieza se mueve con
ella alrededor de su centro); el overlay se escala sobre el icono sin reconstruir
capas y la salida del centro la animan en bloque Composition una sola vez
(`start_control_dismiss`: cada grupo vuela a su icono encogiéndose y
desvaneciéndose, todas a la vez); las miniaturas del panel usan la misma transformación y la vista grande
estilo, color o alineación (izquierda, centro o derecha). El overlay se escala sobre el icono sin reconstruir
capas; las miniaturas del panel usan la misma transformación y la vista grande
muestra una ventana en su sitio real por debajo del dock. El submenú reutiliza `OverlayLayers`
encima del menú y tampoco reconstruye al mover el resaltado. Cada escena cuelga de dos
contenedores: el fondo y el `holder` con el contenido dentro. La opacidad desvanece ambos y la escala agranda
solo el contenido desde el centro del fondo, sin reconstruir capas. El Launchpad usa el mismo compositor en un tercer
árbol visual (`draw_launchpad`) y Preferencias en un cuarto (`draw_settings`): un solo compositor y
una sola cola sirven a todas las ventanas del hilo. La barra superior usa un quinto árbol
(`draw_menubar`, con `WindowHandles.menubar` y la misma escala que el dock) y reutiliza
sus capas igual que los anteriores. La ventana blanca de actualización usa un sexto
(`draw_update` en `scene_update.rs`, con `WindowHandles.update`). Durante su zoom, `blur_stage` captura el contenido con un `CompositionVisualSurface`
y lo muestra desenfocado con un pincel gaussiano (`blur_effect`, propiedad animable `Blur.BlurAmount`); con desenfoque
activo el `holder` se oculta y solo se ve la copia (sin doble imagen), y en reposo la
copia se oculta y no hay efectos activos. Si el efecto no se puede crear, se sigue con zoom y desvanecido. La franja
de Preferencias (`header_veil`) cuelga un desenfoque progresivo reutilizable (`gradual_blur_layer`: capas de borde duro cada vez
más cortas y fuertes y un lavado del color de fondo en curva) con la cabecera por encima; el radio del desenfoque progresivo se puede cambiar en sitio sin reconstruir capas;
si el desenfoque no se puede crear, queda el lavado. Los dibujos (incluidos los glifos Lucide, con la fuente en
memoria de `dokka-win-text`) se pintan al doble de su lado en pantalla, con un mínimo de 128
para que los iconos grandes del dock no pierdan al crecer con la lupa; solo se repintan si
cambia su imagen, nunca al moverse o escalarse. La sombra es del compositor
(`ShadowLayer`: `SpriteVisual` sin pincel con `DropShadow` cuya `Mask` es la
forma vectorial del panel —superficie de un `ShapeVisual` con su rectángulo
redondeado— debajo del cristal; el clip es el anillo exterior menos el
interior —y los vecinos que no debe oscurecer— como `CompositionPath` de
geometría D2D combinada, sin imágenes; si no se puede crear, se ve sin ella).
La pide la escena (`Scene.panel_shadow` para Preferencias, `Overlay.panel_shadow`
o `Overlay.tile_shadow` para el buscador) con color, desenfoque y
desplazamiento del tema; se actualiza al mover o redimensionar sin reconstruir.
Los planos de la escena (`flat_panels`, como los interruptores de Preferencias)
actualizan por fotograma tamaño, tinte, borde y radio sin reconstruir la ventana
(`PanelLayer::update`; `matches` solo exige la misma cantidad). Los planos del
`overlay` (barra, gota e interruptor del volumen) también actualizan por
fotograma tamaño, tinte y radio sin reconstruir y el panel crece de alto sin
parpadear (`overlay_layer_update`: `matches` solo exige la misma cantidad de
planos). Las gotas (`Scene.lifted`) también las pide el volumen, con la misma
sombra del interruptor. El menú compacto a medio abrir se pinta con su gota
(`dropdown_drop.rs`: traducción de `compact.rs` de la librería —`clip_outline`,
`lean`, `content`, `face_on_the_drop`, `paint`, `flex`— sobre el cristal de
contorno libre de `fluid_layer`).

**No hace:** no decide qué dibujar ni crea ventanas. Las miniaturas siempre quedan por encima del resto.
Todavía no se recupera si falla la tarjeta gráfica.

Dibuja además la única ventana del instalador (`installer_renderer.rs`: un solo
árbol visual con `InstallerRenderer`, que reutiliza `Painter` y `SceneLayers`;
la foto de fondo (`installer_background.rs`: decodificada con WIC de Windows,
recortada a las esquinas y bajo el contenido, o color crema si falla) cuelga
del fondo del contenido para no tapar tarjetas ni textos. `SceneRenderer` pide
seis ventanas y no sirve aquí.
