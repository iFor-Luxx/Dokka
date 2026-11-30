import { useState } from 'react';

import { useChoice } from '../choices';
import { Segmented } from '../setup/Segmented';
import { SetupScreen } from '../setup/SetupScreen';
import { LOCAL_ADDRESS, SERVICES } from './services';

const CLIPBOARD =
  'M9 4.5h6v3H9ZM9 6H7a1.5 1.5 0 0 0-1.5 1.5V19A1.5 1.5 0 0 0 7 20.500h10a1.5 1.5 0 0 0 1.5-1.5V7.5A1.5 1.5 0 0 0 17 6h-2';
const SPARK = 'M12 3l1.9 5.6L19.5 10.5 13.9 12.4 12 18l-1.9-5.6L4.5 10.5l5.6-1.9L12 3ZM18.5 16l.8 2.2 2.2.8-2.2.8-.8 2.2-.8-2.2-2.2-.8 2.2-.8.8-2.2Z';

type Props = { onBack: () => void; onSave: () => void };

/**
 * Pantalla para elegir con qué IA funciona Dokka, dentro del paso del
 * asistente. Solo muestra: lo escrito no se guarda ni se envía a ningún sitio.
 */
export function ConfigureScreen({ onBack, onSave }: Props) {
  const [selected, setSelected] = useChoice('service');
  const [key, setKey] = useState('');
  const [address, setAddress] = useState(LOCAL_ADDRESS);
  const service = SERVICES[selected];
  const value = service.local ? address : key;
  const change = service.local ? setAddress : setKey;

  const paste = async () => {
    try {
      change((await navigator.clipboard.readText()).trim());
    } catch {
      // El navegador puede negar el portapapeles: queda pegar a mano.
    }
  };

  return (
    <SetupScreen
      step={7}
      title="Configura tu IA"
      subtitle="Elige con qué inteligencia artificial funcionará Dokka."
      icon={SPARK}
      continueLabel="Guardar"
      canContinue={value.trim().length > 0}
      onBack={onBack}
      onContinue={onSave}
    >
      <div className="divide-y divide-line rounded-[16px] bg-group px-1.5">
        <Segmented
          label="Servicio"
          options={SERVICES.map((option) => option.name)}
          selected={selected}
          onSelect={(index) => {
            setSelected(index);
            // Una clave de un servicio no vale para otro.
            if (index !== selected) setKey('');
          }}
        />
        <div className="flex h-12 items-center gap-3 px-3">
          <span className="shrink-0">{service.local ? 'Dirección' : 'Clave'}</span>
          <input
            key={service.name}
            type={service.local ? 'text' : 'password'}
            value={value}
            onChange={(event) => change(event.target.value)}
            placeholder={service.sample}
            aria-label={service.local ? 'Dirección de Ollama' : `Clave de ${service.name}`}
            autoComplete="off"
            spellCheck={false}
            className="min-w-0 flex-1 border-0 bg-transparent text-right outline-none select-text"
          />
          <button
            type="button"
            onClick={paste}
            aria-label="Pegar"
            title="Pegar"
            className="grid size-7 shrink-0 cursor-pointer place-items-center text-ink-soft hover:text-ink"
          >
            <svg width="17" height="17" viewBox="0 0 24 24" aria-hidden="true">
              <path d={CLIPBOARD} fill="none" stroke="currentColor" strokeWidth="1.7" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
          </button>
        </div>
      </div>

      <p className="m-0 text-center text-[11px] leading-4 text-ink-soft">
        {service.local
          ? 'Todo se procesa en tu PC: lo que le pidas a Dokka no sale de él.'
          : `Tu clave se queda en este equipo. Lo que le pidas a Dokka se envía a ${service.maker}.`}
        <br />
        <a href={service.help} target="_blank" rel="noreferrer" className="text-link hover:underline">
          {service.local ? '¿Dónde consigo Ollama?' : `¿Dónde consigo mi clave de ${service.name}?`}
        </a>
      </p>
    </SetupScreen>
  );
}
