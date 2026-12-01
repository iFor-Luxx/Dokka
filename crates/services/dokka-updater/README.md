# dokka-updater

**Hace:** decide si hay una versión nueva (`pick_update`), limpia las notas
para la tarjeta (`release_notes`) y lleva la actualización en su propio hilo
(`Updater`; `DemoSource` trae datos de ejemplo).

**No hace:** no habla con Windows ni con la red: lo pide por `UpdateSource`.
