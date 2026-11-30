import { AnimatePresence, motion } from 'motion/react';
import { useEffect, useState } from 'react';

import { useChoice } from '../choices';
import { SetupScreen } from '../setup/SetupScreen';
import { Switch } from '../setup/Switch';
import { ConfigureScreen } from './ConfigureScreen';
import { Orb } from './Orb';

const REQUESTS = ['Abre Música', 'Pon el volumen al 40 %', '¿Cuánta batería le queda a mi mouse?', 'Muestra el calendario'];

type Props = { onBack: () => void; onContinue: () => void };

/**
 * Séptimo paso: presenta a Dokka, el asistente. Solo muestra: el asistente
 * todavía no existe.
 */
export function AssistantScreen({ onBack, onContinue }: Props) {
  const [enabled, setEnabled] = useChoice('assistant');
  const [request, setRequest] = useState(0);
  const [configuring, setConfiguring] = useState(false);

  useEffect(() => {
    if (!enabled) return;
    const timer = setInterval(() => setRequest((current) => (current + 1) % REQUESTS.length), 2600);
    return () => clearInterval(timer);
  }, [enabled]);

  // Pantalla propia dentro de este paso; al volver, el interruptor sigue como estaba.
  if (configuring) {
    return <ConfigureScreen onBack={() => setConfiguring(false)} onSave={() => setConfiguring(false)} />;
  }

  return (
    <SetupScreen
      step={7}
      title="Hola, soy Dokka"
      subtitle="Tu asistente en el escritorio. Pídeme cosas hablando o escribiendo."
      art={<Orb awake={enabled} />}
      onBack={onBack}
      onContinue={onContinue}
    >
      <div className="grid h-10 place-items-center">
        <AnimatePresence mode="wait">
          {enabled && (
            <motion.p
              key={request}
              className="m-0 rounded-full bg-group px-4 py-2 text-[14px]"
              initial={{ opacity: 0, y: 8 }}
              animate={{ opacity: 1, y: 0 }}
              exit={{ opacity: 0, y: -8 }}
              transition={{ duration: 0.3 }}
            >
              “Oye Dokka, {REQUESTS[request]}”
            </motion.p>
          )}
        </AnimatePresence>
      </div>
      <div className="rounded-[16px] bg-group px-1.5">
        <Switch label="Activar Dokka" on={enabled} onToggle={() => setEnabled(!enabled)} />
      </div>
      {/* Letra pequeña de privacidad: debe seguir siendo cierta cuando el asistente exista. */}
      <p className="m-0 mt-5 text-center text-[11px] leading-4 text-balance text-ink-soft">
        Dokka no guarda ni recibe tus conversaciones, tu voz ni tus datos. La inteligencia artificial es la tuya: lo que
        le pidas se envía únicamente al servicio que tú configures y se rige por sus condiciones de privacidad.{' '}
        <button type="button" onClick={() => setConfiguring(true)} className="cursor-pointer text-link hover:underline">
          Configurar IA…
        </button>
      </p>
    </SetupScreen>
  );
}
