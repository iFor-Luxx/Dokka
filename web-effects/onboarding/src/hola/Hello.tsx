import { motion, useReducedMotion } from 'motion/react';
import { useEffect, useState } from 'react';

import { Greeting } from './Greeting';
import { BLUR_DELAY, BLUR_PIXELS, BLUR_SECONDS, FONT_FAMILY, GREETINGS, WINDOWS_LEAVE } from './timeline';
import { BACKGROUND, IN_DOKKA, tellDokka } from '../background';

/**
 * Primera pantalla: las ventanas se retiran, el escritorio se difumina poco a
 * poco y, ya difuminado, aparecen los saludos. Dentro de Dokka las ventanas de
 * verdad ya se minimizaron y detrás está la pantalla real: la difumina Dokka.
 */
export function Hello({ onContinue }: { onContinue: () => void }) {
  const still = useReducedMotion() ?? false;
  const [ready, setReady] = useState(false);

  useEffect(() => {
    // Se espera a la fuente y al final del difuminado: nada aparece antes.
    let alive = true;
    const wait = still ? 0 : (BLUR_DELAY + BLUR_SECONDS) * 1000;
    const blur = new Promise((done) => setTimeout(done, wait));
    const font = document.fonts.load(`400 100px ${FONT_FAMILY}`, GREETINGS.join('')).catch(() => []);
    Promise.all([blur, font]).then(() => alive && setReady(true));
    return () => {
      alive = false;
    };
  }, [still]);

  // Con los saludos ya en pantalla, un clic o cualquier tecla pasa al siguiente.
  useEffect(() => {
    if (!ready) return;
    // Los botones de prueba no cuentan como clic para avanzar.
    const next = (event: Event) => {
      if (!(event.target as Element).closest('button')) onContinue();
    };
    window.addEventListener('click', next);
    window.addEventListener('keydown', next);
    return () => {
      window.removeEventListener('click', next);
      window.removeEventListener('keydown', next);
    };
  }, [ready, onContinue]);

  // Dokka muestra la ventana y empieza a difuminar al recibirlo.
  useEffect(() => tellDokka('listo'), []);

  const blurred = { filter: `blur(${BLUR_PIXELS}px)`, scale: 1.08 };

  return (
    <main className="relative grid h-full place-items-center text-white">
      {!IN_DOKKA && (
        <motion.img
          className="absolute inset-0 size-full object-cover"
          src={BACKGROUND}
          alt=""
          initial={still ? blurred : { filter: 'blur(0px)', scale: 1 }}
          animate={blurred}
          transition={{ delay: BLUR_DELAY, duration: BLUR_SECONDS, ease: 'easeInOut' }}
        />
      )}
      <motion.div
        className="absolute inset-0 bg-veil"
        initial={{ opacity: 0 }}
        animate={{ opacity: 1 }}
        transition={{ delay: still ? 0 : BLUR_DELAY, duration: still ? 0 : BLUR_SECONDS }}
      />

      {/* Ventanas de muestra, solo en el navegador. */}
      {!still &&
        !IN_DOKKA &&
        ['top-[14%] left-[10%]', 'top-[32%] right-[9%]'].map((side) => (
          <motion.div
            key={side}
            className={`absolute h-[46%] w-[38%] rounded-[14px] bg-[linear-gradient(var(--color-window-bar)_0_38px,var(--color-white)_38px)] shadow-window ${side}`}
            initial={{ opacity: 1, scale: 1, y: 0 }}
            animate={{ opacity: 0, scale: 0.7, y: 220 }}
            transition={{ delay: 0.25, duration: WINDOWS_LEAVE, ease: [0.4, 0, 0.2, 1] }}
          />
        ))}

      {ready && <Greeting />}
    </main>
  );
}
