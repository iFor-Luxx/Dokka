import { useState } from 'react';

import { SetupScreen } from '../setup/SetupScreen';
import { Switch } from '../setup/Switch';
import { BAR_ITEMS, MenubarPreview } from './MenubarPreview';

const ICON = 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM3 9h18M6 7h4';

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Quinto paso: qué iconos lleva la barra de arriba. Solo muestra: todavía no
 * se guarda ni cambia la barra de Dokka.
 */
export function MenubarScreen({ onBack, onContinue }: Props) {
  const [shown, setShown] = useState<string[]>(BAR_ITEMS.map((item) => item.id));
  const toggle = (id: string) =>
    setShown((current) => (current.includes(id) ? current.filter((other) => other !== id) : [...current, id]));

  return (
    <SetupScreen
      step={5}
      title="Barra superior"
      subtitle="Elige qué quieres ver arriba."
      icon={ICON}
      wide
      onBack={onBack}
      onContinue={onContinue}
    >
      <div className="grid grid-cols-[320px_1fr] items-center gap-4">
        <div className="divide-y divide-line rounded-[16px] bg-group px-1.5">
          {BAR_ITEMS.map((item) => (
            <Switch key={item.id} label={item.name} on={shown.includes(item.id)} onToggle={() => toggle(item.id)} />
          ))}
        </div>
        <MenubarPreview shown={shown} />
      </div>
    </SetupScreen>
  );
}
