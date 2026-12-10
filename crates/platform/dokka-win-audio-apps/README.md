# dokka-win-audio-apps

**Hace:** lista cada app que suena con su volumen y silencio
(`AudioApp`: el volumen mostrado es el máximo de sus sesiones y figura
silenciada solo si todas lo están), cambia el volumen o el silencio de
todas las sesiones de una app y lee/fija su salida (`output_of` y
`set_app_output` en `route.rs`, con la vtabla verificada en dos fuentes:
EarTrumpet —MIT— y SoundSwitch). Cumple `AudioApps`.

**No hace:** no dibuja ni guarda estado.
Pieza aislada y apagable: si algo falla devuelve error sin cerrar Dokka.
