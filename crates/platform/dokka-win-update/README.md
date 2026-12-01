# dokka-win-update

**Hace:** pide las publicaciones a GitHub, descarga el instalador, comprueba su firma y lo abre.
La red es solo HTTPS con WinHTTP y el catálogo se lee con `Windows.Data.Json`, sin dependencias nuevas.

**No hace:** no decide qué versión conviene ni dibuja nada.

**Cómo:** el instalador baja a `%LOCALAPPDATA%\Dokka\updates\DokkaSetup.exe`
(con tope según el tamaño publicado); su firma ECDSA P-256 se comprueba con
CNG leyendo por un handle abierto solo para leer, que se conserva hasta
abrirlo; se abre con `--update` y si el usuario rechaza el permiso se informa
como tal. La clave pública está en `src/public_key.bin` (`X || Y`).
