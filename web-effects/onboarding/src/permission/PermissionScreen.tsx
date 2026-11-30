import { useChoice } from '../choices';
import { SetupScreen } from '../setup/SetupScreen';
import { Switch } from '../setup/Switch';

const SHIELD = 'M12 3l7 2.8v5.4c0 4.6-2.8 7.9-7 9.8-4.2-1.9-7-5.2-7-9.8V5.8L12 3ZM8.8 12.2l2.3 2.3 4.3-4.6';

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Tercer paso: permiso de administrador, apagado hasta que se pida. Solo
 * muestra: todavía no cambia nada en Windows.
 */
export function PermissionScreen({ onBack, onContinue }: Props) {
  const [admin, setAdmin] = useChoice('admin');

  return (
    <SetupScreen
      step={3}
      title="Un permiso, una sola vez"
      subtitle="Cambia la fecha, la hora y otros ajustes de Windows sin que vuelva a preguntarte."
      icon={SHIELD}
      onBack={onBack}
      onContinue={onContinue}
    >
      <div className="rounded-[16px] bg-group px-1.5">
        <Switch label="Abrir Dokka como administrador" on={admin} onToggle={() => setAdmin(!admin)} />
      </div>
      <p className="px-4 text-[13px] leading-5 text-ink-soft">
        Las apps que abras desde Dokka no reciben este permiso. Puedes quitarlo cuando quieras.
      </p>
    </SetupScreen>
  );
}
