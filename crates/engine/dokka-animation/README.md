# dokka-animation

**Hace:** calcula movimientos en el tiempo: resorte sin rebote, salto de lanzamiento,
curvas de frenada (`ease_out_cubic`) y rebote leve (`ease_out_back`), y el
progreso de aparición de un panel (`Reveal`: sube al entrar y baja al salir,
retomando desde donde está si vuelve).

**No hace:** no dibuja, no mide pantallas ni sabe qué es un dock. No usa reloj propio: recibe el tiempo transcurrido.

Además incluye un resorte con duración y rebote como Apple (`PerceptualSpring`,
`SpringStyle`, `SpringParams`): llega sin pasarse con `Smooth`, rebota un poco
con `Bouncy`, y conserva la velocidad al cambiar de destino.

**No hace (resorte perceptual):** no dibuja, no tiene reloj propio, recibe el tiempo transcurrido.
