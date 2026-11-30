# dokka-win-webview

**Hace:** muestra el recorrido inicial a pantalla completa con WebView2
(`OnboardingWindow`): sirve la carpeta de páginas como host virtual
`https://onboarding.dokka`, sin menú contextual, sin zoom, sin barra de
estado y sin herramientas en la versión publicada. Solo navega dentro del
host; las ventanas nuevas se cancelan. Se cierra con `window.close()` y con
Alt+F4; cerrarla no cierra Dokka.

**No hace:** no guarda ni aplica lo elegido; no toca islas ni servicios.
Sin WebView2 o sin carpeta, avisa por `eprintln!` y no deja ventana en blanco.
