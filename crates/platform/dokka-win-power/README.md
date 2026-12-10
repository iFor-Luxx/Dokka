# dokka-win-power

**Hace:** lee si el equipo está enchufado, cuánto falta para cargarse, el
modo de energía y las apps que más gastan (`EnergyStatus` con
`WindowsEnergy`) en un hilo propio; solo trabaja cuando se le pide
(`request_refresh`, `set_enabled`, `set_mode`), sin sondeo continuo.

**No hace:** no adivina datos (lo que falla queda en `None` o vacío), no
cambia nada salvo el modo de energía cuando se le pide, y no dibuja nada.
