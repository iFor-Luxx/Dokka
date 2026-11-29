import '@fontsource/borel/400.css';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { Hello } from './hola/Hello';
import { LanguageScreen } from './language/LanguageScreen';
import './theme.css';

const CHIP = 'cursor-pointer rounded-full bg-replay px-3.5 py-2 text-[13px] text-white';

function App() {
  // Cambiar la clave vuelve a empezar la secuencia desde el principio.
  const [run, setRun] = useState(0);
  // Pantalla a la vista; la dirección (#idioma) la recuerda al recargar.
  const [step, setStep] = useState(() => (location.hash === '#idioma' ? 1 : 0));
  const show = (next: number) => {
    history.replaceState(null, '', next === 1 ? '#idioma' : location.pathname);
    setStep(next);
    setRun((current) => current + 1);
  };
  return (
    <>
      {step === 0 ? <Hello key={run} /> : <LanguageScreen key={run} />}
      {/* Controles solo de desarrollo: aún no está decidido cómo se avanza. */}
      {import.meta.env.DEV && (
        <div className="fixed right-4 bottom-4 flex gap-2">
          <button type="button" className={CHIP} onClick={() => show(0)}>
            1 · Hola
          </button>
          <button type="button" className={CHIP} onClick={() => show(1)}>
            2 · Idioma
          </button>
          <button type="button" className={CHIP} onClick={() => setRun(run + 1)}>
            Repetir
          </button>
        </div>
      )}
    </>
  );
}

const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
