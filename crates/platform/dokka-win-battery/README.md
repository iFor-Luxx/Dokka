# dokka-win-battery

**Hace:** lee la batería del equipo y de los accesorios (`BatteryStatus` con
`WindowsBatteries`) en un hilo propio: cada 5 minutos o cuando se le pide.
`standard/` pregunta a Windows (batería del equipo, Bluetooth y mandos);
`receivers/` pregunta a accesorios con receptor USB, con interruptor aparte.
Si un aparato sigue conectado pero no contesta, conserva su último dato.

**No hace:** no inventa porcentajes, no cambia ajustes de ningún aparato (solo
envía consultas de lectura) y no dibuja nada.
