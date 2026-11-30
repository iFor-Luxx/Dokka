import { useEffect, useState } from 'react';

import { BLUR_PIXELS } from '../hola/timeline';
import { Desktop } from './Desktop';
import { type Effect, EFFECTS, Reveal } from './Reveal';
import { BACKGROUND } from '../background';

/** Lo que dura la aparición, más un respiro antes de la bienvenida. */
const STAY_MS = 3800;

/**
 * Último paso: la tarjeta desaparece y aparece el escritorio, partiendo del
 * mismo fondo difuminado de las pantallas anteriores.
 */
export function DesktopScreen({ onDone }: { onDone: () => void }) {
  const [effect, setEffect] = useState<Effect>('focus');
  const [play, setPlay] = useState(0);

  // Al probar otro efecto la espera vuelve a empezar.
  useEffect(() => {
    const timer = setTimeout(onDone, STAY_MS);
    return () => clearTimeout(timer);
  }, [play, onDone]);

  return (
    <main className="relative h-full overflow-hidden">
      <img
        className="absolute inset-0 size-full scale-[1.08] object-cover"
        style={{ filter: `blur(${BLUR_PIXELS}px)` }}
        src={BACKGROUND}
        alt=""
      />
      <div className="absolute inset-0 bg-veil" />

      <Reveal key={`${effect}-${play}`} effect={effect}>
        <Desktop assemble={effect === 'assemble'} />
      </Reveal>

      {/* Solo en desarrollo: para probar cuál gusta más. */}
      {import.meta.env.DEV && (
        <div className="fixed inset-x-4 top-14 z-10 flex flex-wrap justify-center gap-2">
          {EFFECTS.map((option) => (
            <button
              key={option.effect}
              type="button"
              aria-pressed={option.effect === effect}
              onClick={() => {
                setEffect(option.effect);
                setPlay((current) => current + 1);
              }}
              className="cursor-pointer rounded-full bg-replay px-3.5 py-2 text-[13px] text-white aria-pressed:bg-accent"
            >
              {option.name}
            </button>
          ))}
        </div>
      )}
    </main>
  );
}
