import { AnimatePresence, motion } from 'motion/react';
import { useEffect, useState } from 'react';

import { sendToDokka } from '../choices';
import AeroShards from '../components/react-bits/AeroShards';
import { SetupScreen } from '../setup/SetupScreen';
import { Spinner } from './Spinner';

const TASKS = ['Guardando tus preferencias…', 'Preparando el Dock…', 'Colocando la barra superior…', 'Aplicando la accesibilidad…', 'Casi listo…'];
const TASK_MS = 1400;
// El azul del tema (--color-accent) y uno casi blanco, para que se desvanezca.
// El lienzo no lee los nombres del tema.
const SHARD_COLOR = '#0071e3';
const SHARD_ACCENT = '#e3f1ff';

/**
 * Noveno paso: entrega a Dokka lo elegido y muestra la espera. El avance es de
 * muestra: Dokka lo aplica al momento.
 */
export function SettingUpScreen({ onDone }: { onDone: () => void }) {
  const [done, setDone] = useState(0);

  useEffect(sendToDokka, []);

  useEffect(() => {
    const last = done >= TASKS.length;
    const timer = setTimeout(() => (last ? onDone() : setDone(done + 1)), last ? 600 : TASK_MS);
    return () => clearTimeout(timer);
  }, [done, onDone]);

  const task = TASKS[Math.min(done, TASKS.length - 1)];

  return (
    <SetupScreen
      step={9}
      title="Configurando tu escritorio"
      subtitle="Esto solo tardará un momento."
      art={<Spinner />}
      middle
      // En claro y transparente: sin el fondo negro de fábrica.
      background={<AeroShards lightMode backgroundColor="transparent" shardColor={SHARD_COLOR} accentColor={SHARD_ACCENT} />}
    >
      <div className="mt-4 flex flex-col items-center gap-3">
        <div
          className="h-1.5 w-64 overflow-hidden rounded-full bg-group"
          role="progressbar"
          aria-valuemin={0}
          aria-valuemax={TASKS.length}
          aria-valuenow={done}
          aria-label="Progreso de la configuración"
        >
          <motion.div
            className="h-full rounded-full bg-accent"
            initial={{ width: '4%' }}
            animate={{ width: `${Math.max(4, (done / TASKS.length) * 100)}%` }}
            transition={{ duration: TASK_MS / 1000, ease: 'easeInOut' }}
          />
        </div>
        <div className="grid h-5 place-items-center">
          <AnimatePresence mode="wait">
            <motion.p
              key={task}
              className="m-0 text-[13px] text-ink-soft"
              role="status"
              initial={{ opacity: 0 }}
              animate={{ opacity: 1 }}
              exit={{ opacity: 0 }}
              transition={{ duration: 0.2 }}
            >
              {task}
            </motion.p>
          </AnimatePresence>
        </div>
      </div>
    </SetupScreen>
  );
}
