# dokka-win-install

**Hace:** instala y desinstala Dokka en Windows cumpliendo `Installer`
(`dokka-contracts`), sin ninguna interfaz: cierra Dokka limpio con
`WM_QUIT` para que restaure Windows, escribe `Dokka.exe` (del `payload`) y
`Desinstalar.exe` en Archivos de programa, crea los accesos directos del
menú Inicio y del escritorio, apunta el arranque con Windows y la entrada de
desinstalación en el registro, y abre Dokka sin elevación con
`explorer.exe`. Si algo falla a mitad, deshace lo ya hecho; el disco lleno y
el acceso denegado se devuelven como tales.

**No hace:** no muestra ventanas ni pide elevación (el proceso ya va
elevado), no toca la ventana, la composición ni las islas, y no borra nada
fuera de la carpeta de Dokka salvo su valor de arranque, su entrada de
desinstalación y sus accesos directos (más `%APPDATA%\Dokka` si se pide).

`InstalledDokka` (`uninstall_control.rs`) cumple `UninstallControl` para
Preferencias: `can_uninstall` dice si el ejecutable actual está en la
carpeta de instalación y existe `Desinstalar.exe`; `open_uninstaller` lo
abre con `ShellExecuteW` (`open` + `--uninstall`) en su hilo, con COM
propia, sin cerrar Dokka y registrando el fallo.

`previous_install_options` (`previous_options.rs`) devuelve lo elegido
antes para actualizar sin preguntar: acceso directo si hoy existe el del
escritorio y arranque si hoy existe su entrada; lo ilegible cuenta como
ausente. Reinstalar encima no pide nada nuevo: se cierra Dokka limpio con
`WM_QUIT`, los archivos se apartan como `.bak` antes del renombre (el
diario los devuelve si falla), y los accesos directos y el registro se
sobrescriben guardando lo anterior.
