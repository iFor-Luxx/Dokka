import { motion } from 'motion/react';
import type { ReactNode } from 'react';

import { BLUR_PIXELS } from '../hola/timeline';
import { BACKGROUND, IN_DOKKA } from '../background';

type Props = {
  /** Paso actual, empezando en 1 (el "hola"). */
  step: number;
  title: string;
  subtitle: string;
  /** Dibujo de línea de 24 x 24 que encabeza la pantalla. */
  icon?: string;
  /** Dibujo propio que ocupa el sitio del icono. */
  art?: ReactNode;
  children: ReactNode;
  /** Contenido ancho (con vista previa) en vez de la columna estrecha. */
  wide?: boolean;
  /** Contenido en mitad de la tarjeta, para pantallas sin nada que decidir. */
  middle?: boolean;
  /** Adorno animado que llena la tarjeta por detrás de todo. */
  background?: ReactNode;
  onBack?: () => void;
  onContinue?: () => void;
  continueLabel?: string;
  /** Falso mientras falte algo por rellenar. */
  canContinue?: boolean;
};

const STEPS = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

/**
 * Ventana común de los pasos: escritorio difuminado y tarjeta blanca apaisada
 * de esquinas 26, con icono y título arriba y los controles en el pie.
 */
export function SetupScreen({ step, title, subtitle, icon, art, children, wide, middle, background, onBack, onContinue, continueLabel = 'Continuar', canContinue = true }: Props) {
  return (
    <main className="relative grid h-full place-items-center text-[15px] text-ink">
      {/* Dentro de Dokka detrás está la pantalla real, ya difuminada. */}
      {!IN_DOKKA && (
        <img
          className="absolute inset-0 size-full scale-[1.08] object-cover"
          style={{ filter: `blur(${BLUR_PIXELS}px)` }}
          src={BACKGROUND}
          alt=""
        />
      )}
      <div className="absolute inset-0 bg-veil" />

      <motion.section
        className="relative flex min-h-[540px] w-[860px] max-w-[92vw] flex-col items-center justify-between rounded-[26px] bg-white px-6 pt-8 pb-6 shadow-card"
        initial={{ opacity: 0, y: 18, scale: 0.98 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 0.5, ease: [0.2, 0.8, 0.2, 1] }}
      >
        {background && (
          <div className="absolute inset-0 overflow-hidden rounded-[26px]" aria-hidden="true">
            {background}
          </div>
        )}
        <div className={`relative flex w-full flex-col gap-4 ${wide ? 'max-w-[760px]' : 'max-w-[460px]'} ${middle ? 'my-auto' : ''}`}>
          <header className="flex flex-col items-center pb-2 text-center">
            {art ? (
              <div className="mb-4">{art}</div>
            ) : (
              <svg width="56" height="56" viewBox="0 0 24 24" aria-hidden="true" className="mb-3 text-accent">
                <path d={icon} fill="none" stroke="currentColor" strokeWidth="1.2" strokeLinecap="round" strokeLinejoin="round" />
              </svg>
            )}
            <h1 className="m-0 text-[28px] leading-9 font-bold tracking-tight">{title}</h1>
            <p className="mt-1 text-balance text-ink-soft">{subtitle}</p>
          </header>
          {children}
        </div>

        {/* Pie de la ventana: volver, pasos al centro y la acción, cápsulas pequeñas. */}
        <footer className="relative grid w-full grid-cols-[1fr_auto_1fr] items-center pt-6">
          {onBack && (
            <button
              type="button"
              onClick={onBack}
              className="col-start-1 row-start-1 h-9 cursor-pointer justify-self-start rounded-full bg-black/6 px-6 text-[14px] font-semibold"
            >
              Atrás
            </button>
          )}
          <div className="col-start-2 row-start-1 flex gap-2" role="img" aria-label={`Paso ${step} de ${STEPS.length}`}>
            {STEPS.map((dot) => (
              <span key={dot} className={`h-[7px] rounded-full ${dot === step ? 'w-[22px] bg-ink' : 'w-[7px] bg-dot'}`} />
            ))}
          </div>
          {/* Sin acción (por ejemplo, esperando) no hay botón. */}
          {onContinue && (
            <button
              type="button"
              onClick={onContinue}
              disabled={!canContinue}
              className="col-start-3 row-start-1 h-9 cursor-pointer justify-self-end rounded-full bg-accent px-6 text-[14px] font-semibold text-white disabled:cursor-default disabled:opacity-40"
            >
              {continueLabel}
            </button>
          )}
        </footer>
      </motion.section>
    </main>
  );
}
