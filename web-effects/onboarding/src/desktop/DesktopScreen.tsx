import { motion, useReducedMotion } from 'motion/react';
import { useEffect } from 'react';

import { BACKGROUND, IN_DOKKA } from '../background';
import { BLUR_PIXELS } from '../hola/timeline';

/** Efecto "Acercar": cuándo empieza y cuánto tarda, en segundos. */
const DELAY = 0.3;
const SECONDS = 1.6;

/**
 * Tras configurar: la tarjeta desaparece y el escritorio se acerca hasta quedar
 * nítido. Dentro de Dokka es la foto de la pantalla real del usuario.
 */
export function DesktopScreen({ onDone }: { onDone: () => void }) {
  const still = useReducedMotion() ?? false;

  useEffect(() => {
    const timer = setTimeout(onDone, still ? 0 : (DELAY + SECONDS) * 1000);
    return () => clearTimeout(timer);
  }, [still, onDone]);

  return (
    <main className="relative h-full overflow-hidden">
      {!IN_DOKKA && (
        <img
          className="absolute inset-0 size-full scale-[1.08] object-cover"
          style={{ filter: `blur(${BLUR_PIXELS}px)` }}
          src={BACKGROUND}
          alt=""
        />
      )}
      <div className="absolute inset-0 bg-veil" />
      <motion.img
        className="absolute inset-0 size-full object-cover"
        src={BACKGROUND}
        alt="Tu escritorio"
        initial={still ? false : { opacity: 0, scale: 1.25 }}
        animate={{ opacity: 1, scale: 1 }}
        transition={{ delay: DELAY, duration: SECONDS, ease: [0.65, 0, 0.35, 1] }}
      />
    </main>
  );
}
