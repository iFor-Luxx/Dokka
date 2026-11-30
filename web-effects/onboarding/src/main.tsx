import '@fontsource/borel/400.css';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { DockScreen } from './dock/DockScreen';
import { Hello } from './hola/Hello';
import { LanguageScreen } from './language/LanguageScreen';
import { MenubarScreen } from './menubar/MenubarScreen';
import { PermissionScreen } from './permission/PermissionScreen';
import './theme.css';

// En el orden del recorrido; la dirección (#idioma, #permiso, #dock, #barra) recuerda cuál se ve.
const SCREENS = ['', '#idioma', '#permiso', '#dock', '#barra'];
const NAMES = ['1 · Hola', '2 · Idioma', '3 · Permiso', '4 · Dock', '5 · Barra'];

const CHIP = 'cursor-pointer rounded-full bg-replay px-3.5 py-2 text-[13px] text-white';

function App() {
  // Cambiar la clave vuelve a empezar la secuencia desde el principio.
  const [run, setRun] = useState(0);
  const [step, setStep] = useState(() => Math.max(0, SCREENS.indexOf(location.hash)));
  const show = (next: number) => {
    history.replaceState(null, '', SCREENS[next] || location.pathname);
    setStep(next);
    setRun((current) => current + 1);
  };
  return (
    <>
      {step === 0 && <Hello key={run} />}
      {step === 1 && <LanguageScreen key={run} onContinue={() => show(2)} />}
      {step === 2 && <PermissionScreen key={run} onBack={() => show(1)} onContinue={() => show(3)} />}
      {step === 3 && <DockScreen key={run} onBack={() => show(2)} onContinue={() => show(4)} />}
      {step === 4 && <MenubarScreen key={run} onBack={() => show(3)} onContinue={() => {}} />}
      {/* Controles solo de desarrollo: aún no está decidido cómo se avanza. */}
      {import.meta.env.DEV && (
        <div className="fixed right-4 bottom-4 flex gap-2">
          {NAMES.map((name, index) => (
            <button key={name} type="button" className={CHIP} onClick={() => show(index)}>
              {name}
            </button>
          ))}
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
