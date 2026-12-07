# dokka-liquid-glass

**Hace:** movimiento elástico "Liquid Glass": crece al pasar el cursor, se deja
arrastrar como goma mientras está pulsado y vuelve rebotando. Sirve para
cualquier forma con un `Rect` en reposo.

**No hace:** no dibuja, no lee el ratón ni habla con Windows. No sabe qué es un
dock ni aplica lente: la app le avisa de lo que pasa y coloca lo que devuelven
`bounds` y `corner_radius`.
