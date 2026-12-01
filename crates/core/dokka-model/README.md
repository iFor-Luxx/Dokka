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
(`ControlItem` en su orden de fábrica, `ControlArrangement` con orden, tamaños
y `HiddenControls` como máscara de bits, todo de fábrica por defecto) viven en
`control_item.rs` y `control_arrangement.rs`; `MenubarPreferences.controls` dice
orden, tamaño y cuáles no se ven. Cada control dice además si tiene icono en la barra
(`control_bar_item.rs`: `bar_item` da red, sonido y música, el resto `None`). La barra trae además la batería (`MenubarItem::Battery`, el
primero en `FACTORY_ORDER`, con `battery` encendido por defecto, `battery_bar`
`Icon` o `IconAndPercent`, `battery_panel` `List` o `Rings` y `battery_receivers`;
`DeviceBattery` con `BatteryKind` es el último dato de cada aparato).
