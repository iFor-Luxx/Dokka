import { motion } from 'motion/react';
import { useState } from 'react';

import { BLUR_PIXELS } from '../hola/timeline';
import { Segmented } from './Segmented';

const LANGUAGES = ['Español', 'English', 'Português'];

/**
 * Segunda pantalla: idioma y región, en una tarjeta blanca de esquinas 26,
 * apaisada y con aire. Solo muestra: lo elegido no se guarda ni cambia Windows.
 */
export function LanguageScreen() {
  const [language, setLanguage] = useState(0);
  const [clock, setClock] = useState(0);
  const [week, setWeek] = useState(0);

  return (
    <main className="relative grid h-full place-items-center text-[15px] text-ink">
      <img
        className="absolute inset-0 size-full scale-[1.08] object-cover"
        style={{ filter: `blur(${BLUR_PIXELS}px)` }}
        src="/escritorio.jpg"
        alt=""
      />
      <div className="absolute inset-0 bg-veil" />

      <motion.section
        className="relative flex min-h-[540px] w-[860px] max-w-[92vw] flex-col items-center justify-between rounded-[26px] bg-white px-6 pt-8 pb-6 shadow-card"
        initial={{ opacity: 0, y: 18, scale: 0.98 }}
        animate={{ opacity: 1, y: 0, scale: 1 }}
        transition={{ duration: 0.5, ease: [0.2, 0.8, 0.2, 1] }}
      >
        {/* Tarjeta apaisada (proporción 5:3) con el contenido en una columna centrada. */}
        <div className="flex w-full max-w-[460px] flex-col gap-4">
          <header className="flex flex-col items-center pb-2 text-center">
            {/* Globo del paso, como el icono que encabeza cada pantalla del asistente. */}
            <svg width="56" height="56" viewBox="0 0 24 24" aria-hidden="true" className="mb-3 text-accent">
              <path
                d="M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM3 12h18M12 3c2.5 2.5 3.6 5.5 3.6 9s-1.1 6.500-3.6 9c-2.500-2.5-3.600-5.5-3.6-9s1.1-6.5 3.600-9Z"
                fill="none"
                stroke="currentColor"
                strokeWidth="1.2"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
            <h1 className="m-0 text-[28px] leading-9 font-bold tracking-tight">Idioma y región</h1>
            <p className="mt-1 text-ink-soft">Así verás la hora y el calendario.</p>
          </header>

          {/* Filas concéntricas con el grupo: 16 fuera, 6 de aire y 10 dentro. */}
          <div className="flex flex-col gap-0.5 rounded-[16px] bg-group p-1.5" role="radiogroup" aria-label="Idioma">
            {LANGUAGES.map((name, index) => (
              <button
                key={name}
                type="button"
                role="radio"
                aria-checked={index === language}
                onClick={() => setLanguage(index)}
                className="flex h-11 cursor-pointer items-center justify-between rounded-[10px] px-3 aria-checked:bg-white aria-checked:shadow-chip"
              >
                {name}
                <svg
                  width="16"
                  height="16"
                  viewBox="0 0 16 16"
                  aria-hidden="true"
                  className={`text-accent ${index === language ? 'opacity-100' : 'opacity-0'}`}
                >
                  <path
                    d="M3 8.5l3.5 3.5L13 4.5"
                    fill="none"
                    stroke="currentColor"
                    strokeWidth="2"
                    strokeLinecap="round"
                    strokeLinejoin="round"
                  />
                </svg>
              </button>
            ))}
          </div>

          <div className="divide-y divide-line rounded-[16px] bg-group px-1.5">
            <Segmented label="Formato de hora" options={['14:30', '2:30 p. m.']} selected={clock} onSelect={setClock} />
            <Segmented label="La semana empieza" options={['Lunes', 'Domingo']} selected={week} onSelect={setWeek} />
          </div>

        </div>

        {/* Pie de la ventana: pasos al centro y la acción, una cápsula pequeña, a la derecha. */}
        <footer className="grid w-full grid-cols-[1fr_auto_1fr] items-center self-end pt-6">
          <div className="col-start-2 flex gap-2" role="img" aria-label="Paso 2 de 6">
            {[0, 1, 2, 3, 4, 5].map((step) => (
              <span key={step} className={`h-[7px] rounded-full ${step === 1 ? 'w-[22px] bg-ink' : 'w-[7px] bg-dot'}`} />
            ))}
          </div>
          <button
            type="button"
            className="h-9 cursor-pointer justify-self-end rounded-full bg-accent px-6 text-[14px] font-semibold text-white"
          >
            Continuar
          </button>
        </footer>
      </motion.section>
    </main>
  );
}
