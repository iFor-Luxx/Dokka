type Host = { chrome?: { webview?: { postMessage: (message: string) => void } } };

const webview = (window as Host).chrome?.webview;

/** `true` dentro de Dokka; `false` en el navegador, donde todo es de muestra. */
export const IN_DOKKA = webview !== undefined;

/** Dentro de Dokka, la pantalla real del usuario; en el navegador, una de muestra. */
export const BACKGROUND = IN_DOKKA ? 'https://captura.dokka/pantalla.bmp' : '/escritorio.jpg';

export function tellDokka(message: string) {
  webview?.postMessage(message);
}
