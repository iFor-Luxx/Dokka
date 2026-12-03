# dokka-shell

**Hace:** es el ejecutable; arranca Dokka y conecta las piezas. Pasa al compositor
la fuente del sistema y los bytes de la fuente de iconos Lucide (en memoria,
sin instalar). Muestra la barra superior (`menubar.rs`: icono, app al frente
con `foreground_app` + `NameCache` y hora con `local_time` (y el hoy del calendario);
fila derecha a la izquierda de la fecha (de derecha a izquierda: centro de control,
buscar, idioma como texto con el código real, música, red, volumen y batería a
la izquierda del todo con su dibujo según los datos, con "NN %" si así está
ajustado) con su panel real por icono (medido con su `<x>_size`,
colocado bajo su icono sin salirse salvo el buscador, separado de la barra y
centrado a lo ancho de la pantalla);
su menú reutiliza `context_menu.rs` para Preferencias, escritorio, administrador, reiniciar y
salir, con `menubar_menu_dismissed` antes de Preferencias, administrador, ajustes
y apps nuevas y `menubar_hide` al salir o reiniciar; su calendario comparte `calendar_panel`
con el dock (misma tarjeta y píldora, a la derecha bajo el reloj) y se cierra
al repetir la hora, al pulsar fuera, al perder el foco o al abrir el menú, la fila o un
panel del dock (y al revés; solo uno abierto a la vez, también entre iconos de la fila:
repetir el mismo lo cierra); mientras la barra está desplegada no se abren
previas) en su ventana (`menubar_show` con las medidas del tema, ventana de 480 para
que quepa el idioma con una docena de filas y que crece con el monitor para el
buscador separado, sin tocar la reserva, y `draw_menubar`), redibujándola solo si cambia
(`MenubarPainted`: mes, hover, idioma, apertura y datos de cada panel incluidos).
Los paneles viven un archivo por panel en el shell (`menubar_volume.rs`,
`menubar_brightness.rs`, `menubar_network.rs`, `menubar_language.rs`, `menubar_music.rs`,
`menubar_battery.rs`, `menubar_search.rs`: el shell les pasa `VolumeState`/brillo/`NetworkState`/
`Vec<LanguageEntry>`/`NowPlayingInfo`/`Vec<DeviceBattery>`/`Vec<AudioOutput>` y ejecuta su `MenubarAction` en
`run_menubar_action`; el centro de control delega en esas mismas variantes; la
batería (`WindowsBatteries` apagado al nacer, `set_enabled` y `set_receiver_reading`
al arrancar y al cambiar Preferencias, copia a la barra solo si cambió, `request_refresh`
al abrir y cada 30 s con el panel abierto) sin acciones dentro. El segundo plano (`background_panel`:
cristal único Tahoe con título, una fila por app con círculo suave, icono real y nombre
recortado, hasta diez filas según la ventana, "Sin apps en segundo plano" si no hay,
capas constantes y golpe por fila) lo rellena `menubar_background.rs` cada `Tick` con la
revisión del `TrayHost` (`apply_background_apps` al arrancar según Preferencias, error
una vez y parte apagada; `TrayActivate`/`TrayMenu` cierran con `menubar_menu_dismissed`
para no devolver el foco; clic derecho con `MenubarRightClicked`: en una app en
segundo plano abre su menú y en una pieza del centro abre su menú de tamaños
(`control_right_clicked`), y `dismiss_menubar` cierra primero ese menú con Esc
o al perder el foco sin cerrar el panel).
Volumen cada `Tick` y salidas al abrir el panel y tras elegir (`ChooseOutput`
las cambia, las relee con el volumen y deja el panel abierto; un error se
avisa una vez y la sección desaparece); brillo DDC sin esperar (`SystemBrightness`
en su hilo, último valor cada `Tick`, relectura solo al abrir el centro y
`BrightnessSetLevel` con valor adelantado; sin DDC no hay tarjeta y el panel
es el de antes); los 6 interruptores del sistema del centro (`menubar_toggles.rs`
con `WinSystemToggles` detrás de `Arc<dyn SystemToggles>` en la sesión, en su
propio hilo sin bloquear: al abrir el centro pide `refresh()` y pasa lo último
conocido a la isla, cada ~2 s con el centro abierto lo mismo por el `Tick`
(`tick_toggles`; con el centro cerrado no se sondea) y `ToggleSystem` lo pone
en ese valor (si falla se registra y se sigue; sin servicio los 6 salen
"No disponible" y el resto sigue); red e idioma cada pocos `Tick` y al abrir (el idioma solo
con la fila cerrada, antes de tomar el foco); música cada `Tick` con la pausa
adelantada al instante por el monitor. El `Tick` además cierra solo el centro
de control tras 6 s sin uso con el cursor fuera (`tick_control_idle`, por el
mismo camino que `MenubarDismissed`: empieza la salida en bloque de
`menubar_dismiss.rs` (Composition vuela cada pieza a su icono una sola vez
y cuenta el tiempo hasta el cierre real, que solo entonces recoge la
ventana; el foco vuelve al instante y los fotogramas se piden solo mientras
dura para ese temporizado, sin repintar la capa ni hilos nuevos);
los demás paneles no cambian. El buscador filtra el catálogo del
Escritorio más las fijadas (como el Launchpad) con `filter_search_order` e
iconos de `IconCache`; flechas, Enter, clic y Esc. Con la galería del modo
editar la ventana pasa a todo el alto del monitor (como el buscador) y vuelve
a su alto al cerrar; el teclado de la barra escribe en su casilla y la rueda
(`MenubarWheel`) desplaza su columna o sus secciones, con la plataforma
limitada a entregar ese evento. Pide al dock abrir el menú
(con si la barra está oculta o en automático) y ejecuta su `MenuAction`; mientras el menú
está abierto, el overlay del menú y su submenú tienen prioridad. «Añadir app…» fija la elegida
en el diálogo; «Preferencias» abre la ventana de configuración (o la trae al frente);
atiende su foco (semáforos grises sin foco), sus botones abajo y arrastres
(`MenubarPressed` fija el volumen o el brillo ya —o arma el arrastre de piezas
en modo editar—, `MenubarMoved` lo sigue, `MenubarClicked` al soltar coloca o
cancela; Esc llega como `MenubarDismissed`), su búsqueda (teclear, Retroceso, Enter,
flechas y Esc) y su historial atrás/adelante, y solo la repinta si cambió lo dibujado;
«Reiniciar Dokka» relanza el ejecutable actual. Las acciones de apps e iconos del sistema
viven en `app_menu_actions.rs` (activar, abrir, administrador, carpeta, cerrar la del frente,
salir sin matar, carpetas del explorador, papelera y Launchpad por el mismo camino que su icono);
guarda `SystemAppActions` y `SystemRecycleBin` en la sesión. Un error de una acción se registra
sin cerrar Dokka. Es dueño de si la barra está
oculta y del modo manual/automático (lo guarda en disco; en automático la oculta ya y en cada
arranque, con `resize`) y siempre la devuelve al salir, al reiniciar y al terminar `run`,
incluso con error; ocultar libera además su sitio con el ocultar automático y lo devuelve
al mostrar, con marcador en disco solo si lo puso Dokka. Lo ajustado en Preferencias se guarda con `PreferencesFile`
(`PreferencesStore`) y se aplica en el acto (`apply_preferences.rs`: sesión, dock,
previas y barra, con `resize`; `set_taskbar_auto` guarda el modo y oculta o muestra
la barra de Windows ya reutilizando `taskbar_mode.rs`; `load_preferences` lo recupera
al arrancar antes de dibujar; sin previas no se abre ninguna y se cierra la abierta;
un error al leer o guardar se registra y se sigue). Lo ocultado desde el modo
editar del centro (`ControlsChanged`) se guarda por ese mismo camino
(`apply_controls`: mismo archivo, `set_shown` en la barra y copia de
Preferencias sincronizada aunque esté abierta) y el panel sigue en modo editar. Encender
el icono de un control en la barra (`ShowInMenubar`, desde `ControlItem::bar_item`)
se guarda igual (`apply_show_in_menubar`: sin tocar el orden, ya encendido no
hace nada). Volver el centro a fábrica desde Preferencias (`ResetControlCenter`)
también (`apply_reset_controls`). `preview_safety` recupera la salida del panel con el
cursor real (cada fotograma, cada segundo y cada 200 ms solo con panel) y
cierra el panel si otro primer plano llega por `Refresh` sin el cursor
encima, sin quitarlo de debajo del cursor. `dock_fit.rs` pega la ventana
al borde (margen 0) mientras una app ocupa la pantalla con auto-ocultado,
para que el píxel 0 siga dentro de la ventana al volver; sin oclusión usa
el margen habitual.

**No hace:** no contiene lógica. Se cierra con Ctrl+C.

Mientras la barra de Windows deba estar oculta, se vuelve a ocultar en cada aviso y cada 5 segundos por el `Tick`, y se reactiva su ocultar automático si se perdió sin escribir en disco.

Traer una ventana al frente pasa siempre por `window_activation.rs`.

El actualizador (`updates.rs`, `update_window.rs`): arranca `Updater` con la
versión del paquete (si falla, parte apagada) y la fuente real, o la falsa con
`--update-demo` solo en depuración; `set_preferences` al arrancar y con cada
cambio; cada `Tick` reparte el estado si cambió (ventana abierta, Preferencias y
aviso de la barra, con `Idle`/`Checking` conservado), muestra la tarjeta sin
cierre solo hasta elegir (marcador en disco con hora, salvo demo que sale una
vez por arranque y sin marcador; nunca con otro panel, Launchpad o pantalla
completa; al mostrarla recuerda la hora y guarda cuándo volver a mirar en vez
de leer el archivo en cada `Tick`; "Más tarde", el clic fuera o Esc cierran y
vuelve a avisar pasadas 24 h aunque Dokka siga abierto o se reinicie) y ejecuta
los pedidos (`Open` abre la ventana; `Install` instala y la abre para ver el
avance); la ventana (centrada con sombra, arrastrable, rueda, Esc, repintado por
`painted`) ejecuta `install`/`cancel`/`retry`/`close` y busca al abrir sin nada
conocido.

Diagnóstico `DOKKA_FRAME_STATS=1` (temporal, `frame_stats*.rs`): escribe
`%LOCALAPPDATA%\Dokka\frame_stats.txt` con las rachas de `Frame` (como antes,
cada 5 s si siguen) y, en reposo, como mucho cada 5 s con los eventos que ya
llegan (sin temporizadores): por grupo (`tick`, `refresh`, `puntero` con
movimientos y salidas, `otros`) cuántos hubo, duración media/p95/máx y cuántos
por segundo desde el arranque; arranque en ms desde el inicio de `main` hasta
terminar el primer dibujo del dock (`pendiente` si aún no dibujó); y cuántas
veces se dibujó el dock y cuántas se saltó por no cambiar (`dock_paint.rs`).
Muestras acotadas a 2048 por serie. La memoria del proceso no se mide: con lo
permitido (sin `unsafe` en `apps/`, sin dependencias nuevas, sin tocar
`platform/`) no hay forma de leerla. Sin la variable no reserva ni mide.
