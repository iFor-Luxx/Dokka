import { useState } from 'react';

import { SetupScreen } from '../setup/SetupScreen';

const SHIELD = 'M12 3l7 2.8v5.4c0 4.6-2.8 7.9-7 9.8-4.2-1.9-7-5.2-7-9.8V5.8L12 3ZM8.8 12.2l2.3 2.3 4.3-4.6';

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Tercer paso: permiso de administrador, apagado hasta que se pida. Solo
 * muestra: todavía no cambia nada en Windows.
 */
export function PermissionScreen({ onBack, onContinue }: Props) {
  const [admin, setAdmin] = useState(false);

  return (
    <SetupScreen
      step={3}
      title="Un permiso, una sola vez"
      subtitle="Cambia la fecha, la hora y otros ajustes de Windows sin que vuelva a preguntarte."
      icon={SHIELD}
      onBack={onBack}
      onContinue={onContinue}
    >
      <button
        type="button"
        role="switch"
        aria-checked={admin}
        onClick={() => setAdmin(!admin)}
        className="group flex h-14 cursor-pointer items-center justify-between rounded-[16px] bg-group px-4"
      >
        Abrir Dokka como administrador
        <span className="flex h-6 w-11 rounded-full bg-switch-off p-0.5 transition-colors group-aria-checked:bg-switch-on">
          <span className="size-5 rounded-full bg-white shadow-chip transition-transform group-aria-checked:translate-x-5" />
        </span>
      </button>
      <p className="px-4 text-[13px] leading-5 text-ink-soft">
        Las apps que abras desde Dokka no reciben este permiso. Puedes quitarlo cuando quieras.
      </p>
    </SetupScreen>
  );
}
