import { type ReactNode, useState } from 'react';

import { SetupScreen } from '../setup/SetupScreen';
import { Switch } from '../setup/Switch';
import { AccessibilityPreview, type Option, type Settings } from './AccessibilityPreview';

const ICON = 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM12 7.5h.01M7.5 10.5c3 1 6 1 9 0M12 11.2v3M12 14.2l-2.2 3.6M12 14.2l2.2 3.6';

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Sexto paso: ajustes para ver y moverse con comodidad. Solo muestra: todavía
 * no se guarda ni cambia Dokka.
 */
export function AccessibilityScreen({ onBack, onContinue }: Props) {
  const [active, setActive] = useState<Option>('blur');
  const [settings, setSettings] = useState<Settings>({ blur: 18, stillness: false, contrast: false, largeText: false });
  const change = (option: Option, next: Partial<Settings>) => {
    setActive(option);
    setSettings((current) => ({ ...current, ...next }));
  };
  // Pasar por una fila (o enfocarla con el teclado) ya enseña su miniatura.
  const row = (option: Option, children: ReactNode) => (
    <div onPointerEnter={() => setActive(option)} onFocusCapture={() => setActive(option)}>
      {children}
    </div>
  );

  return (
    <SetupScreen
      step={6}
      title="Accesibilidad"
      subtitle="Ajusta Dokka para verlo con comodidad."
      icon={ICON}
      wide
      onBack={onBack}
      onContinue={onContinue}
    >
      <div className="grid grid-cols-[320px_1fr] items-center gap-4">
        <div className="divide-y divide-line rounded-[16px] bg-group px-1.5">
          {row(
            'blur',
            <label className="flex h-12 items-center justify-between gap-4 px-3">
              Desenfoque
              <input
                type="range"
                min={0}
                max={30}
                value={settings.blur}
                onChange={(event) => change('blur', { blur: Number(event.target.value) })}
                className="w-36 cursor-pointer accent-accent"
              />
            </label>,
          )}
          {row(
            'motion',
            <Switch label="Reducir movimiento" on={settings.stillness} onToggle={() => change('motion', { stillness: !settings.stillness })} />,
          )}
          {row(
            'contrast',
            <Switch label="Más contraste" on={settings.contrast} onToggle={() => change('contrast', { contrast: !settings.contrast })} />,
          )}
          {row(
            'text',
            <Switch label="Texto más grande" on={settings.largeText} onToggle={() => change('text', { largeText: !settings.largeText })} />,
          )}
        </div>
        <AccessibilityPreview active={active} settings={settings} />
      </div>
    </SetupScreen>
  );
}
