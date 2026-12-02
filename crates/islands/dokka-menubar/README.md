# dokka-menubar

**Hace:** barra superior estilo macOS de lado a lado (30 de alto): icono
Lucide de Dokka a 20, nombre de la app activa en negrita a la izquierda, fila
de iconos pulsables a la izquierda de la fecha en el orden guardado en
Preferencias (la fila de arriba de la lista queda a la izquierda; la hora no
se ordena y va siempre al final)
y la hora a la derecha. El clic en el icono abre debajo el mismo menú
de cristal del dock (`menu_panel` sin punta); el clic en la hora abre
debajo el calendario de la barra (`calendar_panel` con su píldora de
flechas), alineado a la derecha bajo el reloj; cada icono visible de la fila abre
debajo su panel real (`volume_panel`, `network_panel`, `language_panel`,
`music_panel`, `search_panel`, `control_center_panel`, `background_panel`), medido con su
`<x>_size` y colocado bajo su icono sin salirse del ancho (el buscador va
separado de la barra, centrado a lo ancho de la pantalla, con sombra suave
bajo la casilla y la tarjeta). `set_shown(MenubarPreferences)` elige qué iconos se ven
y en qué orden, y qué controles del centro se ocultan: los apagados no se dibujan
ni reciben clics, los demás se recolocan sin huecos según `order` y si estaba
abierto su panel se cierra (también si cambia el orden con un panel abierto);
si el centro está abierto y cambia su arreglo, su tamaño se recalcula sin
cerrarlo; el filtrado y el orden
viven en `logic/tray.rs` (`is_shown` y `saved_order`: añadir un `TrayKind`
nuevo es una línea en cada uno) y la huella lo nota. La burbuja "Editar
controles" abre el modo editar (`control_editing` en el estado, con su hueco
en la huella; lógica en `logic/control_center_edit.rs`): cada pieza visible
lleva su "−" y no hace su acción; un "−" oculta ese control al momento y
avisa `ControlsChanged` para guardarlo; cerrar, pulsar fuera o Esc
sale del modo (cerrando). Navega meses con las flechas, con hover, midiendo siempre
6 filas con los vecinos atenuados; la hora y la fila se resaltan suave (plano, como el icono) al
pasar o con su panel abierto. Solo uno de los nueve a la vez: abrir uno cierra
los demás. Guarda el nombre, la hora, el hoy, el código de idioma, si el menú,
el calendario o la fila están abiertos, el desfase de mes,
los resaltados y los datos de cada panel (volumen, brillo DDC, red, idiomas, segundo plano con iconos
por identidad, canción y
carátula, texto y resultados de búsqueda); decide el clic, el botón abajo y el arrastre
del deslizador y devuelve `MenubarAction`. En modo editar el botón abajo arma
además la espera del arrastre de piezas (`control_pending`) y el movimiento la
convierte en vuelo (`control_drag`, en la huella para repintar); la suelta
coloca con `ControlsChanged` y el Esc cancela por el cierre normal. El centro se cierra solo tras 6 s
sin uso con el cursor fuera de su panel y sin clics, arrastres ni teclas
(`logic/control_idle.rs`: cuenta un `Tick` de 1 s; con el cursor encima o
arrastrando no se cierra y cualquier uso reinicia; el shell lo cierra por el
camino normal). Al cerrarse (también por clic fuera o Esc) no desaparece
de golpe: cada pieza vuela por separado hacia su icono de la barra,
encogiéndose y desvaneciéndose, escalonadas desde la más cercana
(`logic/control_dismiss.rs` con la orden de `dokka-scene` y los tiempos de
`dokka-theme`, animadas por Composition); el foco vuelve al instante,
dentro no acepta clics mientras dura y la huella incluye si se está cerrando. Da su `Scene` (con el menú, el
calendario o el panel real como `overlay`) y sus zonas activas (la franja y,
abierto, lo desplegado con su hueco; el buscador la casilla y la tarjeta con el
aire de la sombra para no recortarla, sin los huecos vacíos; en modo editar
el área cubre también lo que sobresalen los "−"; el clic en ese
aire no hace nada y no cierra; con la galería las zonas son la galería y el
centro; con tarjeta de actualización abierta, su hueco bajo el icono). Con aviso pendiente
(`UpdateNotice`) muestra además a la izquierda de la fila el icono de
actualización con punto naranja y, una sola vez por aviso, su tarjeta
estilo notificación (`update_card` con "Más tarde" e "Instalar"/"Probar")
bajo ese icono: el icono no es ordenable ni sale en Preferencias; la tarjeta
se queda hasta elegir (sin cierre solo), el clic fuera o Esc equivalen a
"Más tarde" y el clic dentro fuera de los botones no hace nada. La galería (`logic/control_gallery.rs`) guarda categoría (0: todas),
búsqueda y los dos desplazamientos: elige categoría, filtra por nombre sin
tildes, añade el control quitado al momento con el mismo
`ControlsChanged` (los del centro salen atenuados sin responder),
"Aceptar" cierra galería y modo editar, la rueda desplaza su columna o sus
secciones y el teclado de la barra escribe en su casilla. Un control con
icono en la barra (`ControlItem::bar_item`: red, sonido y música) avisa
`ShowInMenubar` para encenderlo, que el shell guarda por el mismo camino
que Preferencias sin tocar el orden. El clic derecho sobre una pieza abre
su menú (`logic/control_menu.rs` con `menu_panel` reutilizado: tamaños con
marca, "Añadir a la barra superior" solo con icono aún apagado y "Quitar";
modal ligero fundido sobre el centro, sin cierre solo ni respuesta del resto
mientras está abierto). Expone `MenubarPainted` para repintar
solo si cambia (datos de los paneles y progreso del fundido incluidos) y `TrayKind` para saber qué
panel está abierto.

**No hace:** no crea ventanas, no habla con Windows ni guarda en disco.
No mide texto: el reloj va centrado en su hueco derecho y el idioma en el suyo.

## Dónde vive cada panel real (un archivo por panel en `src/logic/`)

Cada panel usa su pieza de `dokka-components` (una carpeta por panel con
`mod.rs`, `props.rs`, `view.rs`...) con la forma común:

- `pub fn <x>_size(...) -> dokka_scene::Size`
- `pub fn <x>_panel(theme, iconos, bounds: Rect, ...) -> dokka_scene::Overlay`
- `pub fn <x>_hit(bounds, x, y, ...) -> Option<<X>Hit>`
- `pub struct <X>Icons { .. }` con `new(theme)` (dibujos creados una vez)

| Archivo | Enganche |
|---|---|
| `volume.rs` | `open_volume` (mide y coloca), `set_volume`, `set_audio_outputs` (recoloca el alto), gesto de botón abajo y arrastre del deslizador con `VolumeSetLevel` en vivo, `ChooseOutput` por índice |
| `network.rs` | `open_network`, `set_network`, clic en ajustes |
| `language.rs` | `open_language`, `set_languages`, elección de idioma |
| `music.rs` | `open_music`, `set_now_playing` (canción y carátula), botón anterior/pausa/siguiente; expone `artwork` para reutilizarla |
| `battery.rs` | `open_battery`, `set_batteries` (cierra si se vacía como la música, recoloca si cambia con el panel abierto), icono del equipo o del de menos batería con `IconAndPercent` ("NN %" con su ancho) y panel con `battery_panel`/`battery_panel_size` sin acciones |
| `search.rs` | `open_search` (separado de la barra, centrado a lo ancho), texto, flechas, Enter y resaltado; `set_search_results` recoloca al cambiar las filas |
| `control_center.rs` | `open_control_center` con los datos combinados (incluida la carátula, el arreglo de `shown`, el brillo y los 6 interruptores en sus props, con `set_brightness` que recoloca el alto, `set_system_toggles` que guarda el último estado sin recolocar —el tamaño no depende de ellos— y `set_shown` que lo recoloca si cambia el arreglo); los deslizadores delegan en volumen y brillo (`VolumeSetLevel` / `BrightnessSetLevel` en vivo, con recuerdo de cuál se arrastra), los botones en sus variantes (vista de tareas, proyectar, calculadora, recorte, reloj y tareas son variantes nuevas), el clic en un interruptor emite `ToggleSystem(interruptor, valor)` con adelanto optimista (sin estado no hace nada) y la tarjeta de red abre el panel de red |
| `control_idle.rs` | cierre solo del centro tras 6 s (`IDLE_CLOSE_SECONDS` del tema) con el cursor fuera y sin clics, arrastres ni teclas: cuenta un `Tick` de 1 s, decide en `control_should_auto_close` (el modo editar y el vuelo quedan excluidos ahí) y el shell cierra por el camino normal |
| `control_center.rs` | `open_control_center` con los datos combinados (incluida la carátula, el arreglo de `shown` y el brillo en sus props, con `set_brightness` que recoloca el alto y `set_shown` que lo recoloca si cambia el arreglo); los deslizadores delegan en volumen y brillo (`VolumeSetLevel` / `BrightnessSetLevel` en vivo, con recuerdo de cuál se arrastra), los botones en sus variantes (vista de tareas, proyectar, calculadora, recorte, reloj y tareas son variantes nuevas) y la tarjeta de red abre el panel de red; la burbuja y los "−" pasan `editing` a tamaño, panel y golpe; el centro aporta `preview_panels`/`preview_size` para dibujar la galería igual |
| `control_dismiss.rs` | salida del centro en bloque (destino y tiempo hasta el cierre real, clics ignorados, cancelación al reabrir o cambiar de panel, galería al instante; la anima Composition) |
| `control_center_edit.rs` | modo editar (`control_editing`, `enter_control_edit`, `hide_control` que oculta al momento y reacomoda; al entrar resetea la galería) |
| `control_gallery.rs` | galería del modo editar (`is_gallery_open`, `gallery_rect` centrada sin tapar el centro, `gallery_overlay` en el `submenu` sobre el centro, `gallery_click` con categoría/control/aceptar, `gallery_typed`/`gallery_erased` con el teclado de la barra, `gallery_scroll` con la rueda y `tick_gallery_cursor`; el control quitado se añade con `show_at_end`) |
| `control_drag.rs` | arrastre del panel en modo editar (pulsar una pieza arma la espera, mover más de `DRAG_THRESHOLD` empieza el vuelo en `control_drag`, soltar sobre el panel reordena con `drop_target` y avisa `ControlsChanged`, fuera o Esc cancela) |
| `control_drag_gallery.rs` | origen del arrastre desde la galería (`gallery_press_item` con `gallery_control_at`: solo lo quitado arma espera; al soltar sobre el panel entra en ese sitio) |
| `background.rs` | `open_background`, `set_background_apps` (recoloca el alto si está abierto), clic izquierdo `TrayActivate`, clic derecho `TrayMenu` y hover |
| `control_menu.rs` | menú de clic derecho sobre una pieza (`control_menu_rows` con tamaños con marca, "Añadir a la barra superior" y "Quitar"; `open_control_menu` junto al cursor, `click_over_control_menu` modal que aplica `ControlsChanged`/`ShowInMenubar`, `move_over_control_menu` con su resaltado, fundido sobre el centro en el mismo `Overlay`; el cierre solo por inactividad lo excluye) |
| `update.rs` | aviso de actualización: `set_update_notice` (guarda el aviso o lo quita con su tarjeta y su pedido; un aviso nuevo rearma la tarjeta única), `show_update_card` (una sola vez, bajo el icono, cerrando lo demás), `rearm_update_card` (permite mostrarla de nuevo con el mismo aviso), `take_update_request` (`Option<UpdateRequest>`: `Open` tras el icono, `Install` tras "Instalar"/"Probar"; "Más tarde" se resuelve dentro), `close_update_card` (para el Esc y el clic fuera, que equivalen a "Más tarde") e `is_update_open` |
| `open.rs` | cajas de la franja y `open_tray`, que reparte a cada `open_<panel>` |
| `tray.rs` | `TrayKind`, celdas de la fila y colocación (`tray_place`, `tray_place_centered` del buscador estilo Spotlight con el alto del monitor) |
| `click.rs` | `click` (suelta el arrastre), `pressed` (fija el nivel ya) y `pointer_moved` (lo sigue arrastrando); el menú de pieza va primero en `pointer_moved` y `click_over_tray` (ganchos pequeños marcados para el agente F) |
| `pointer.rs` | resaltados de la fila y de cada panel (limpia también el del menú de pieza) |

`view/tray.rs` llama a cada `<x>_panel` con el mismo `bounds` y dibuja los
iconos de la barra según los datos; `view/bar.rs` pone la galería en el
`submenu`, encima del centro. Los iconos de cada panel se crean una vez
en `Menubar::new`. Medidas nuevas van en `dokka-theme/src/measures/menubar_tray.rs`;
iconos nuevos, en un archivo propio de `dokka-icons` (no en `lucide.rs`, casi lleno).

| Panel | Datos que le pasa el shell | Cómo vuelve su acción |
|---|---|---|
| Batería | `Vec<DeviceBattery>` cada `Tick` si cambió (`set_batteries`) | sin acciones al hacer clic dentro |
| Volumen | `VolumeState` cada `Tick` y `Vec<AudioOutput>` al abrir y tras elegir | `VolumeSetLevel(f32)` / `VolumeToggleMute` / `ChooseOutput(usize)` / `OpenSoundSettings` |
| Red | `NetworkState` cada pocos `Tick` y al abrir | `OpenNetworkSettings` |
| Música | `NowPlayingInfo` y carátula (`artwork`) cada `Tick` | `MusicPrevious` / `MusicToggle` / `MusicNext` |
| Idioma | `Vec<LanguageEntry>` + código (leído antes de tomar el foco) | `ChooseLanguage(id)` / `OpenLanguageSettings` |
| Buscar | resultados filtrados (`set_search_results`) | `SearchOpen(index)` |
| Centro de control | combinados de arriba, con la carátula en sus props, brillo (`set_brightness`) al abrir y estado de los 6 interruptores (`set_system_toggles`, en la huella) | delega en las variantes de cada panel y en `TaskView` / `Project` / `Calculator` / `ScreenClip` / `Clock`, con `BrightnessSetLevel(f32)` para la Pantalla y `ToggleSystem(interruptor, valor)` para sus interruptores; en modo editar avisa `ControlsChanged(ControlArrangement)` |
| Segundo plano | `Vec<BackgroundApp>` (nombre limpio + icono) si cambia la revisión | `TrayActivate(id)` / `TrayMenu(id)` |
| Actualización | `UpdateNotice` con `set_update_notice` (`None` lo quita todo); tarjeta única con `show_update_card(bar_width)` y nueva muestra con `rearm_update_card` | pedido único con `take_update_request()` tras el icono (`Open`) o "Instalar"/"Probar" (`Install`); el shell abre la ventana blanca y con `Install` además instala; cierra con `close_update_card` en el Esc |
