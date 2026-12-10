# dokka-scene

**Hace:** describe qué se debe dibujar (formas, medidas y colores).

- `Text` admite alineación (`TextAlign::Center`, `Left` o `Right`) respecto a `x`.
- `Shape::Glyph` es un glifo de la fuente de iconos, centrado en (`x`, `y`).
- `Label` es la etiqueta flotante: texto de una línea con la posición de su
  punta; la plataforma mide el texto y la muestra como píldora de cristal
  (radio = mitad del alto) con punta del mismo tinte y borde. `side` dice
  dónde está el icono (`Below` abajo como hoy, `After` a la izquierda con la
  etiqueta a la derecha, `Before` al revés); `center_y` y `bottom` (punta)
  colocan las laterales.
- `Overlay` añade `highlight`, `dividers`, `cursors` (el cursor tras un texto:
  la plataforma mide ese texto y lo coloca) y `pointer` (la punta del menú:
  centro y altura; base = 2 × altura; nace en el borde hacia el dock
  —abajo, izquierda o derecha según `side`— y usa su tinte y su borde). Orden: panel, punta, resaltado, líneas, puntos, textos, iconos.
- `Overlay` lleva `panel_shadow`: sombra suave opcional bajo el fondo, con su
  forma redondeada; hoy nadie la pide, pero cualquier panel puede pedirla.
- `Overlay` lleva `tile_shadow`: sombra suave opcional bajo cada pieza
  (`tiles`), con su forma redondeada; solo el buscador la pide.
- `Overlay` lleva `icons` sobre el resaltado, junto a los textos (el chevrón del menú).
- `Overlay` lleva `flat_panels`: rectángulos planos (sin cristal) para barras y tarjetas.
- `Overlay` lleva `tiles`: piezas de cristal separadas, como en el Centro de control de Tahoe.
- `Overlay` lleva `fused`: grupos de piezas que se pintan como un solo cristal
  fundido, con sus contornos ya calculados; sus miembros no se pintan sueltos.
- `Overlay` lleva `opacity` y escala con origen (`scale` y `origin`): los paneles
  animados crecen desde el icono; el menú siempre vale 1.
- `Scene` añade `panel_shadow`: sombra suave opcional bajo el fondo, con su
  forma redondeada; solo Preferencias la pide.
- `Scene` añade `texts` sueltos, `highlight` opcional para el Launchpad y
  `submenu` opcional para el segundo panel del menú (mismo cristal, sin punta).
- `Scene` añade `flat_panels`: planos (tinte y borde, sin cristal) sobre el
  cristal de la misma ventana, como el buscador, la selección y el hover de
  Preferencias; el dock y el Launchpad no los usan.
- `Scene` añade `lifted`: piezas levantadas sobre el contenido y bajo la
  franja, como la gota del interruptor de Preferencias y los tiradores del
  volumen; el resto va vacío.
- `Scene` añade `clipped`: lista recortada sobre el `overlay` y bajo las
  levantadas, como las apps del volumen (`area` con su recorte, planos,
  textos e iconos); el resto va `None`.
- `LiftedPiece` es cristal con su sombra para una pieza levantada.
- `Scene` añade `opacity` y `scale`: cuánto se ve todo (1 en reposo) y cuánto
  escala el contenido sobre el fondo, con origen en su centro. El dock siempre vale 1.
- `Scene` añade `blur`: desenfoque gaussiano del contenido en unidades lógicas
  (0 en reposo, máximo del tema durante el zoom del Launchpad).
- `Scene` añade `header_veil`: franja difusa bajo la cabecera (rectángulo,
  tinte, radio e intensidad) con las piezas que van nítidas por encima;
  solo Preferencias la pide.
- `ControlDismiss` es la salida del centro en bloque: destino en la barra
  y tiempos por pieza, descritos una sola vez para que Composition las anime.
- `Shadow` es la sombra negra suave (color con su alfa, desenfoque y
  desplazamiento) que pide una `Scene` bajo su fondo o un `Overlay` bajo su
  fondo o sus piezas.
- `dropdown_drop` son los datos puros del menú compacto a medio abrir: la gota
  (`DropdownDropFrame` con los campos de `DropFrame` de la librería) más el
  menú (`Overlay`), su botón (`trigger`) y su sombra.

**No hace:** no dibuja ni habla con Windows. Las medidas son lógicas, sin escalar por DPI.
