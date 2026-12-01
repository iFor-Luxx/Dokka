# dokka-updates

**Hace:** la ventana blanca de actualización: novedades, progreso, al día y error.

- `UpdateWindow::new(theme, current)` crea la ventana con la versión instalada.
  `set_status` guarda el estado del servicio y vuelve arriba de las novedades;
  `scene` dibuja la `Scene` y `painted` dice lo ya dibujado para repintar
  solo si cambió. `release` traduce el golpe en `UpdateAction`
  (`Close`, `Install`, `Cancel`, `Retry`); la isla no descarga ni instala.
- Contenido de 560 × 480 con esquinas de 26, todo blanco. La ventana exterior
  añade el aire de la sombra por cada lado (`SHADOW_MARGIN`, como Preferencias):
  `pointer_moved`, `press`, `release` y `drag_zone` reciben coordenadas de esa
  ventana exterior y les quitan el margen antes de mirar los controles.
- Disponible estable: título, versión instalada y tamaño, tarjeta de novedades
  con rueda (`scroll`) y pie con "Más tarde" e "Instalar". En prueba, etiqueta
  "Versión de prueba" con su aviso y botones "Omitir" y "Probar ahora".
  Descargando: bajado y total ("5,4 de 8,8 MB"), barra y "Cancelar".
  Instalando: aviso del permiso y cierre solo. Al día y error, centrados, con
  su marca dibujada (nunca texto): "Listo" al día; "Cerrar" y "Reintentar" al
  fallar, con el motivo (red, firma, permiso rechazado u otro). Solo el
  semáforo rojo responde (cierra); la franja superior sin controles arrastra.
- Las novedades van línea a línea y recortadas con "…" (`NOTES_*_MAX`): la isla
  no mide fuentes. El azulejo azul con mini dock y las marcas de estado salen
  de `dokka-icons/src/update_window.rs`; colores y medidas, solo del tema.

**No hace:** no busca, no descarga, no comprueba firmas ni abre el instalador;
avisa al shell con `UpdateAction`. No añade componentes a `dokka-components`:
el botón, los semáforos y la barra que ya hay son de otra geometría o locales
de su isla (como en el instalador); la ventana dibuja los suyos en `view/`.
