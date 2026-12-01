# dokka-config

**Hace:** guarda y lee las apps fijadas en `%APPDATA%\Dokka\pinned_apps.txt` (`PinnedAppsStore`),
una por línea: nombre, tabulador y ruta. Guarda si la barra se oculta sola en
`%APPDATA%\Dokka\taskbar_mode.txt` (`TaskbarModeFile`): `auto` o `manual`. Guarda
las preferencias en `%APPDATA%\Dokka\preferences.txt` (`PreferencesFile`,
`PreferencesStore`): una por línea como `clave=valor` (`dock.icon_scale`,
`dock.magnification`, `dock.magnification_strength`, `dock.position`
(`left`/`bottom`/`right`), `dock.auto_hide`, `dock.animate_launch`,
`dock.show_indicators`, `dock.previews`, `menubar.battery`, `menubar.volume`, `menubar.network`,
`menubar.music`, `menubar.language`, `menubar.search`, `menubar.control_center`,
`menubar.background_apps`, `menubar.battery_bar` (`icon`/`icon_percent`),
`menubar.battery_panel` (`list`/`rings`), `menubar.battery_receivers`,
`menubar.hidden_controls` (nombres en minúsculas
separados por comas, en el orden de fábrica; lo desconocido se ignora y vacío
es nada oculto), `menubar.control_order` (los 13 nombres de `ControlItem` en el
orden elegido; lo repetido, desconocido o mal escrito se ignora y lo que falte
se añade en orden de fábrica; solo se escribe si no es de fábrica) y
`menubar.control_sizes` (`pieza:tamaño` separados por comas, solo los distintos
del tamaño de fábrica; lo mal escrito o lo que la pieza no admite se ignora;
solo se escribe si hay alguno distinto), `menubar.battery_bar` (`icon` o `percent`), `menubar.battery_panel`
(`rings` o `list`), `menubar.battery_receivers` (`true` o `false`; lo desconocido
deja el defecto), `menubar.order` (`battery,volume,network,music,background_apps,language,search,control_center`
de izquierda a derecha; un orden guardado sin `battery` se completa sin perder el orden del usuario), `general.hour_24` y `general.week_starts_monday`
(formato de 24 horas y semana desde el lunes, propios de Dokka), `updates.automatic` y
`updates.test_versions` (buscar versiones al abrir y una vez al día, y ofrecer
las de prueba; de fábrica `true` y `false`); sin archivo devuelve los valores de fábrica, las
claves desconocidas o los valores mal escritos se ignoran (el orden incompleto,
repetido o mal escrito conserva los válidos en su orden y añade los que falten
en el orden de fábrica, sin fallar), los números se
limitan a su rango y la escritura es atómica (borrador y renombre). El detalle
vive dividido: `preferences_dock.rs` (dock), `preferences_general.rs` (fecha e
idioma), `preferences_updates.rs` (actualizaciones), `preferences_menubar.rs` (barra)
y `preferences_controls.rs` (orden, tamaños y ocultos del centro).
Guarda además en `%APPDATA%\Dokka\update_notice.txt` la última versión nueva
de la que se avisó con la hora en que se mostró (`UpdateNoticeMarker`):
`is_due(version, ahora)` dice si toca avisar (otra versión, nunca avisada o
pasadas 24 h) y `remember(version, ahora)` lo guarda; un archivo ilegible o
con el formato viejo cuenta como pendiente. No toca el recorrido inicial.
Marca en `%APPDATA%\Dokka\taskbar_autohide.txt` si Dokka activó el ocultar
automático de la barra y debe quitarlo (`TaskbarAutohideMarker`): solo existe
mientras lo puso Dokka; si el usuario ya lo tenía no se marca nada.

**No hace:** no decide qué se fija.
