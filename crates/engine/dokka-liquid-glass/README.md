# dokka-liquid-glass

**Hace:** movimiento elástico "Liquid Glass": crece al pasar el cursor, se deja
arrastrar como goma mientras está pulsado y vuelve rebotando. Sirve para
cualquier forma con un `Rect` en reposo. Calcula la fusión líquida: agrupa
las piezas que se tocan (`fuse`) y mezcla sus campos hasta unir sus
contornos (`fluid_blend`); `flex` deja que la pieza agarrada alcance a sus
vecinas y `pulled` dice cuánto se ha apartado.

**No hace:** no dibuja, no lee el ratón ni habla con Windows. No sabe qué es un
dock ni aplica lente: la app le avisa de lo que pasa y coloca lo que devuelven
`bounds` y `corner_radius`; nadie pinta aún la fusión.
