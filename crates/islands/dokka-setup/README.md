# dokka-setup

**Hace:** isla de la ventana del instalador propio: pantallas de bienvenida,
opciones, avance, listo, error, desinstalación y actualización. Produce su `Scene` de
720 × 540 (desplazada por el aire de la sombra en un solo sitio) y emite
`SetupAction`; el fundido al cambiar de pantalla lo anima la propia isla en
bloque con `advance`.

Con `Setup::new_update` abre ya en el avance ("Actualizando Dokka"), sin
bienvenida ni opciones; al terminar muestra "Dokka se actualizó" y al fallar
"No se pudo actualizar" (reintentar conserva el modo).

**No hace:** no crea ventanas, no habla con Windows, no conoce la
implementación del contrato del instalador (`dokka-contracts` y
`dokka-win-install` los usa la app). El avance real lo hace la app en un
hilo aparte; la isla solo muestra el paso y la fracción que le fijan con
`set_progress`. La foto de fondo la dibuja la plataforma bajo la escena.
