import { useState } from 'react';

import { BAR_ITEMS } from './menubar/MenubarPreview';

/**
 * Lo elegido en el recorrido. Se recuerda al ir atrás y adelante, y al final se
 * entrega a Dokka. La clave de la IA no pasa por aquí: no se guarda.
 */
const DEFAULTS = {
  language: 0,
  /** 0: 24 horas. 1: 12 horas. */
  clock: 0,
  /** 0: lunes. 1: domingo. */
  week: 0,
  admin: false,
  dockPosition: 1,
  dockSize: 36,
  dockMagnify: true,
  barShown: BAR_ITEMS.map((item) => item.id),
  accessibility: { blur: 18, stillness: false, contrast: false, largeText: false },
  assistant: true,
  service: 0,
};

type Choices = typeof DEFAULTS;

const kept: Choices = { ...DEFAULTS };

/** Como `useState`, pero lo elegido sobrevive al cambiar de pantalla. */
export function useChoice<K extends keyof Choices>(key: K) {
  const [value, setValue] = useState<Choices[K]>(() => kept[key]);
  const choose = (next: Choices[K]) => {
    kept[key] = next;
    setValue(() => next);
  };
  return [value, choose] as const;
}

const DOCK_POSITIONS = ['left', 'bottom', 'right'];
/** Tamaño del control que corresponde al Dock de fábrica. */
const DOCK_NORMAL_SIZE = 36;

type Dokka = { chrome?: { webview?: { postMessage: (message: string) => void } } };

/**
 * Entrega a Dokka lo que ya sabe aplicar, con las mismas claves de su archivo
 * de preferencias. En el navegador no hace nada.
 */
export function sendToDokka() {
  const lines = [
    `general.hour_24=${kept.clock === 0}`,
    `general.week_starts_monday=${kept.week === 0}`,
    `dock.position=${DOCK_POSITIONS[kept.dockPosition]}`,
    `dock.icon_scale=${(kept.dockSize / DOCK_NORMAL_SIZE).toFixed(4)}`,
    `dock.magnification=${kept.dockMagnify}`,
    ...BAR_ITEMS.map((item) => `menubar.${item.id}=${kept.barShown.includes(item.id)}`),
  ];
  (window as Dokka).chrome?.webview?.postMessage(lines.join('\n'));
}
