# dokka-contracts

**Hace:** define los traits que las islas usan para pedir cosas a Windows o a los servicios.
`AppCatalog` lista las apps instaladas para el Launchpad; `AppLauncher` las abre.
`WindowControl` trae al frente, minimiza, cierra (`WM_CLOSE`), fija por encima y dice cuál de varias está más al frente.
`AppActions` abre como administrador y muestra el archivo en su carpeta; `RecycleBin` vacía la
papelera con la confirmación de Windows.

`VolumeControl`, `NetworkStatus` y `KeyboardLanguages` sirven a los iconos de la derecha de la barra.
`AudioOutputs` lista las salidas activas y cambia la predeterminada.
`AudioApps` da el volumen, el silencio y la salida de cada app que suena.
`BrightnessControl` da el brillo del monitor principal por DDC/CI
(`brightness` de 0 a 1, `None` sin DDC) y lo cambia sin esperar.
`SystemInfo` da el resumen del equipo para "Acerca de este PC" sin bloquear
(último valor + pedir refresco, como el brillo) y abre sus páginas
(`SystemPage`: pantalla, almacenamiento, informe, fecha y hora, e idioma y
región). El resumen trae además fecha y hora e idioma y región de Windows.
También da el desglose de almacenamiento por categorías (`storage` +
`request_storage` solo al abrir el apartado + `cancel_storage` al salir).

**No hace:** no implementa ninguno. Las implementaciones irán en `platform/` y `services/`.

Cambiar un contrato requiere aprobación.

`SystemTray` da los iconos de las apps en segundo plano y reenvía sus clics; `PreferencesStore`
guarda lo ajustado en Preferencias.

`DateTimeControls` escribe fecha y hora desde Preferencias, en su hilo y
tras un clic: automáticas, servidor validado, fecha manual válida, zona
automática y zona (con `SeTimeZonePrivilege` solo en la llamada).
`can_change_protected` dice si el proceso está elevado; sin elevar, lo
protegido se atenúa y no responde. Si algo falla, se registra, se relee y
la pantalla muestra el valor real.

`Installer` instala y desinstala Dokka en Windows sin interfaz
(`InstallOptions`: arrancar con Windows y acceso directo en el escritorio;
`InstallStep` avisa del paso y del avance total de 0.0 a 1.0;
`InstallFailure`: sin espacio, Dokka no se pudo cerrar, falta el contenido,
acceso denegado u otro motivo). Lo cumple `dokka-win-install`.

`UninstallControl` abre el desinstalador desde Preferencias
(`can_uninstall` dice si está instalado; `open_uninstaller` abre
`Desinstalar.exe --uninstall` en su hilo, sin cerrar Dokka). Lo cumple
`InstalledDokka` en `dokka-win-install`.

`OnboardingWindow` muestra el recorrido inicial sobre la pantalla del usuario
(`run` espera a que se cierre y devuelve lo elegido). Lo cumple
`OnboardingViewer` en `dokka-win-webview`.
