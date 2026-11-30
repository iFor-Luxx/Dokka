# dokka-win-webview

**Hace:** muestra el recorrido inicial sobre la pantalla del usuario con
WebView2 (`OnboardingWindow`): minimiza las ventanas abiertas y deja ver la
pantalla real, en vivo y cada vez más difuminada. Además la fotografía una vez
para las miniaturas. Sirve la carpeta de páginas como
`https://onboarding.dokka` y la foto como `https://captura.dokka`; la borra al
cerrar. Sin menú contextual, sin zoom y sin herramientas en la versión
publicada. Se cierra con `window.close()` y con Alt+F4.

**No hace:** no guarda ni aplica lo elegido (lo devuelve); no envía la foto a
ningún sitio. Si falla, avisa por `eprintln!` y no deja ventana en blanco.
