# dokka-model

**Hace:** define qué es una app, una ventana y una app dentro del dock.

**No hace:** no cambia el estado, no habla con Windows, no dibuja. No depende de ningún otro crate.

También define las preferencias del usuario (`Preferences`, con `general` para
el formato de 24 horas y el primer día de la semana, propios de Dokka) y un icono de la bandeja (`TrayItem`).
El resumen del equipo (`SystemSummary`, todo opcional: lo que no se lee es
`None` y se muestra "No disponible") sirve a "Acerca de este PC" y trae además
fecha y hora (`DateTimeSummary`: automáticas, servidor NTP, zona automática y
su nombre) e idioma y región (`LocaleSummary`: idiomas preferidos, región,
calendario, temperatura, sistema de medida, patrones y ejemplos), con su
desglose de almacenamiento por categorías (`StorageBreakdown`, cada campo
`None` mientras se calcula) y otros discos (`OtherDisk`).
El volumen trae además la salida activa (`AudioOutput`). Los controles del centro
(`ControlItem` en su orden de fábrica, `HiddenControls` como máscara de bits vacía
por defecto) viven en `control_item.rs`; `MenubarPreferences.hidden_controls` dice
cuáles no se ven. La barra trae además la batería (`MenubarItem::Battery`, el
primero en `FACTORY_ORDER`, con `battery` encendido por defecto, `battery_bar`
`Icon` o `IconAndPercent`, `battery_panel` `List` o `Rings`, `battery_receivers`,
`battery_energy` y `volume_apps` (volumen por app, encendido por defecto);
`DeviceBattery` con `BatteryKind` es el último dato de cada aparato). Las apps
que suenan (`AudioApp`: id estable, nombre, ejecutable, nivel, silencio y
salida opcional) las guarda la barra para el mezclador del volumen.
La energía del equipo (`EnergyState`: enchufado, minutos para cargarse, `mode`
opcional y `apps` que más gastan como `EnergyApp` con `EnergyMode`) la guarda
la barra para el panel de batería.
