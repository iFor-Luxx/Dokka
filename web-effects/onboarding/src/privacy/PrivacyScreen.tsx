import { useState } from 'react';

import { SetupScreen } from '../setup/SetupScreen';
import { PolicyList } from './PolicyList';

const LOCK = 'M7 10.5h10a1.5 1.5 0 0 1 1.5 1.5v7a1.5 1.5 0 0 1-1.5 1.5H7A1.5 1.5 0 0 1 5.5 19v-7A1.5 1.5 0 0 1 7 10.5ZM8.5 10.5V8a3.5 3.5 0 0 1 7 0v2.5M12 14.5v2';
const SUBTITLE = 'Lo que hace Dokka con tu información, sin letra escondida.';

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Octavo paso: datos y privacidad. Se ve el principio, cortado con puntos
 * suspensivos; «Leer más» estira la misma tarjeta con el resto. Sin barra de
 * desplazamiento.
 */
export function PrivacyScreen({ onBack, onContinue }: Props) {
  const [reading, setReading] = useState(false);

  return (
    <SetupScreen
      step={8}
      title="Datos y privacidad"
      subtitle={SUBTITLE}
      icon={LOCK}
      onBack={onBack}
      onContinue={onContinue}
    >
      <PolicyList open={reading} />
      <button
        type="button"
        onClick={() => setReading(!reading)}
        aria-expanded={reading}
        className="flex cursor-pointer items-center gap-1.5 self-start text-[13px] text-link hover:underline"
      >
        <svg width="14" height="14" viewBox="0 0 16 16" aria-hidden="true">
          <circle cx="8" cy="8" r="8" fill="currentColor" />
          <path d="M8 7v5M8 4.4v.1" stroke="var(--color-white)" strokeWidth="2" strokeLinecap="round" />
        </svg>
        {reading ? 'Leer menos' : 'Leer más…'}
      </button>
      <p className="m-0 text-center text-[12px] text-ink-soft">Al continuar, aceptas estas condiciones.</p>
    </SetupScreen>
  );
}
