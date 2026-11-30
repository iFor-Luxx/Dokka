import { useCallback, useState } from 'react';

import { AccessibilityScreen } from './accessibility/AccessibilityScreen';
import { AssistantScreen } from './assistant/AssistantScreen';
import { DesktopScreen } from './desktop/DesktopScreen';
import { DockScreen } from './dock/DockScreen';
import { IN_DOKKA } from './background';
import { Hello } from './hola/Hello';
import { LanguageScreen } from './language/LanguageScreen';
import { MenubarScreen } from './menubar/MenubarScreen';
import { PermissionScreen } from './permission/PermissionScreen';
import { PrivacyScreen } from './privacy/PrivacyScreen';
import { SettingUpScreen } from './setting-up/SettingUpScreen';
import { WelcomeScreen } from './welcome/WelcomeScreen';

// En el orden del recorrido; la dirección (#idioma, #permiso, #dock, #barra, #accesibilidad, #dokka, #privacidad, #configurando, #escritorio, #bienvenido) recuerda cuál se ve.
const SCREENS = ['', '#idioma', '#permiso', '#dock', '#barra', '#accesibilidad', '#dokka', '#privacidad', '#configurando', '#escritorio', '#bienvenido'];
const NAMES = ['1 · Hola', '2 · Idioma', '3 · Permiso', '4 · Dock', '5 · Barra', '6 · Accesibilidad', '7 · Dokka', '8 · Privacidad', '9 · Configurando', '10 · Escritorio', '11 · Bienvenido'];

const CHIP = 'cursor-pointer rounded-full bg-replay px-3.5 py-2 text-[13px] text-white';

export function App() {
  // Cambiar la clave vuelve a empezar la secuencia desde el principio.
  const [run, setRun] = useState(0);
  const [step, setStep] = useState(() => Math.max(0, SCREENS.indexOf(location.hash)));
  const show = (next: number) => {
    history.replaceState(null, '', SCREENS[next] || location.pathname);
    setStep(next);
    setRun((current) => current + 1);
  };
  // Estables para no reiniciar las esperas de las pantallas que avanzan solas.
  const jump = useCallback((next: number) => {
    history.replaceState(null, '', SCREENS[next]);
    setStep(next);
  }, []);
  const showLanguage = useCallback(() => jump(1), [jump]);
  // Dentro de Dokka no hay escritorio de muestra: el real aparece al cerrar.
  const showDesktop = useCallback(() => jump(IN_DOKKA ? 10 : 9), [jump]);
  const showWelcome = useCallback(() => jump(10), [jump]);
  return (
    <>
      {step === 0 && <Hello key={run} onContinue={showLanguage} />}
      {step === 1 && <LanguageScreen key={run} onContinue={() => show(2)} />}
      {step === 2 && <PermissionScreen key={run} onBack={() => show(1)} onContinue={() => show(3)} />}
      {step === 3 && <DockScreen key={run} onBack={() => show(2)} onContinue={() => show(4)} />}
      {step === 4 && <MenubarScreen key={run} onBack={() => show(3)} onContinue={() => show(5)} />}
      {step === 5 && <AccessibilityScreen key={run} onBack={() => show(4)} onContinue={() => show(6)} />}
      {step === 6 && <AssistantScreen key={run} onBack={() => show(5)} onContinue={() => show(7)} />}
      {step === 7 && <PrivacyScreen key={run} onBack={() => show(6)} onContinue={() => show(8)} />}
      {step === 8 && <SettingUpScreen key={run} onDone={showDesktop} />}
      {step === 9 && <DesktopScreen key={run} onDone={showWelcome} />}
      {step === 10 && <WelcomeScreen key={run} />}
      {/* Atajos solo de desarrollo para saltar a cualquier pantalla. */}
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
