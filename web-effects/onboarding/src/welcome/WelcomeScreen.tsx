import { AnimatePresence, motion } from 'motion/react';
import { useEffect, useState } from 'react';

import { IN_DOKKA, tellDokka } from '../background';
import { Desktop } from '../desktop/Desktop';

const TIPS = [
  {
    title: 'Tu Dock',
    text: 'Abre tus apps y arrástralas para ordenarlas.',
    path: 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM7 15.5h10',
  },
  {
    title: 'La barra superior',
    text: 'Sonido, red, batería y buscador, a un clic.',
    path: 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM3 9h18M6 7h4',
  },
  {
    title: 'Preferencias',
    text: 'Cambia cuando quieras todo lo que acabas de elegir.',
    path: 'M4 8h10M18 8h2M4 16h2M10 16h10M16 5.5v5M8 13.5v5',
  },
];

/**
 * Último paso: la ventana de bienvenida sobre el escritorio. Es una simulación:
 * en la app la dibujará Dokka en Rust.
 */
export function WelcomeScreen() {
  const [open, setOpen] = useState(true);
  // Dokka encoge la ventana a este cuadro y arranca debajo con su animación.
  useEffect(() => tellDokka('bienvenida'), []);
  // Dentro de Dokka esto cierra la ventana; en el navegador solo se va el cuadro.
  const finish = () => {
    setOpen(false);
    window.close();
  };

  return (
    <main className="relative grid h-full place-items-center overflow-hidden text-ink">
      {!IN_DOKKA && (
        <div className="absolute inset-0">
          <Desktop />
        </div>
      )}

      <AnimatePresence>
        {open && (
          <motion.section
            className="relative flex w-[480px] max-w-[92vw] flex-col rounded-[26px] border border-white/70 bg-white/85 p-5 shadow-card backdrop-blur-2xl"
            role="dialog"
            aria-label="Bienvenido a Dokka"
            initial={{ opacity: 0, scale: 0.94, y: 16 }}
            animate={{ opacity: 1, scale: 1, y: 0 }}
            exit={{ opacity: 0, scale: 0.96 }}
            transition={{ type: 'spring', bounce: 0.2, duration: 0.6, delay: 0.2 }}
          >
            {/* Botón de cerrar de ventana de Mac. */}
            <button
              type="button"
              onClick={finish}
              aria-label="Cerrar"
              className="size-3 cursor-pointer rounded-full bg-window-close"
            />
            <h1 className="mt-4 mb-0 text-center text-[28px] leading-9 font-bold tracking-tight">Bienvenido a Dokka</h1>
            <p className="mt-1 mb-0 text-center text-[15px] text-ink-soft">Tu escritorio ya está listo.</p>

            <ul className="mx-0 my-6 flex list-none flex-col gap-4 px-6">
              {TIPS.map((tip) => (
                <li key={tip.title} className="flex items-center gap-4">
                  <svg width="32" height="32" viewBox="0 0 24 24" aria-hidden="true" className="shrink-0 text-accent">
                    <path d={tip.path} fill="none" stroke="currentColor" strokeWidth="1.4" strokeLinecap="round" strokeLinejoin="round" />
                  </svg>
                  <span className="flex flex-col">
                    <span className="text-[14px] font-semibold">{tip.title}</span>
                    <span className="text-[13px] leading-[18px] text-ink-soft">{tip.text}</span>
                  </span>
                </li>
              ))}
            </ul>

            <button
              type="button"
              onClick={finish}
              className="h-9 cursor-pointer self-center rounded-full bg-accent px-10 text-[14px] font-semibold text-white"
            >
              Empezar
            </button>
          </motion.section>
        )}
      </AnimatePresence>
    </main>
  );
}
