import { useChoice } from '../choices';
import { Segmented } from '../setup/Segmented';
import { SetupScreen } from '../setup/SetupScreen';
import { Switch } from '../setup/Switch';
import { DockPreview, type DockPosition } from './DockPreview';

const ICON = 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM7 15.5h10';
const POSITIONS: DockPosition[] = ['left', 'bottom', 'right'];

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Cuarto paso: el Dock, probándolo a la vista. Lo elegido se aplica al Dock de
 * Dokka al terminar.
 */
export function DockScreen({ onBack, onContinue }: Props) {
  const [position, setPosition] = useChoice('dockPosition');
  const [size, setSize] = useChoice('dockSize');
  const [magnify, setMagnify] = useChoice('dockMagnify');

  return (
    <SetupScreen
      step={4}
      title="Tu Dock"
      subtitle="Pruébalo aquí: lo que ves es lo que tendrás."
      icon={ICON}
      wide
      onBack={onBack}
      onContinue={onContinue}
    >
      <div className="grid grid-cols-[320px_1fr] items-center gap-4">
        <div className="divide-y divide-line rounded-[16px] bg-group px-1.5">
          <Segmented label="Posición" options={['Izquierda', 'Abajo', 'Derecha']} selected={position} onSelect={setPosition} />
          <label className="flex h-12 items-center justify-between gap-4 px-3">
            Tamaño
            <input
              type="range"
              min={28}
              max={46}
              value={size}
              onChange={(event) => setSize(Number(event.target.value))}
              className="w-40 cursor-pointer accent-accent"
            />
          </label>
          <Switch label="Ampliar al pasar" on={magnify} onToggle={() => setMagnify(!magnify)} />
        </div>
        <DockPreview position={POSITIONS[position]} size={size} magnify={magnify} />
      </div>
    </SetupScreen>
  );
}
