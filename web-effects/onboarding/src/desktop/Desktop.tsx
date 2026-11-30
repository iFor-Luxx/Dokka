import { motion } from 'motion/react';

import { APPS } from '../dock/DockPreview';
import { BAR_ITEMS } from '../menubar/MenubarPreview';
import { BACKGROUND } from '../background';

const ENTER = { type: 'spring', bounce: 0.25, duration: 0.8 } as const;

/**
 * El escritorio ya con Dokka: barra arriba y Dock abajo. Con `assemble`, el
 * fondo se aclara y cada pieza entra desde su borde.
 */
export function Desktop({ assemble }: { assemble: boolean }) {
  return (
    <div className="relative size-full text-ink">
      <motion.img
        className="absolute inset-0 size-full object-cover"
        src={BACKGROUND}
        alt="Tu escritorio con Dokka"
        initial={assemble ? { opacity: 0 } : false}
        animate={{ opacity: 1 }}
        transition={{ duration: 1.2, delay: 0.2 }}
      />
      <motion.div
        className="absolute inset-x-0 top-0 flex h-9 items-center justify-between bg-white/55 px-4 text-[14px] font-medium backdrop-blur-xl"
        initial={assemble ? { y: -40 } : false}
        animate={{ y: 0 }}
        transition={{ ...ENTER, delay: 1.1 }}
      >
        <span className="font-bold">Explorador</span>
        <div className="flex items-center gap-4">
          {BAR_ITEMS.map((item) => (
            <svg key={item.id} width="18" height="18" viewBox="0 0 24 24" role="img" aria-label={item.name}>
              <path d={item.path} fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
            </svg>
          ))}
          <span>14:00</span>
        </div>
      </motion.div>
      <motion.div
        className="absolute inset-x-0 bottom-3 flex justify-center"
        initial={assemble ? { y: 100 } : false}
        animate={{ y: 0 }}
        transition={{ ...ENTER, delay: 1.4 }}
      >
        {/* Concéntrico: iconos con radio 28 % y 9 de aire alrededor. */}
        <div className="flex gap-2 rounded-[24px] border border-white/70 bg-white/50 p-[9px] backdrop-blur-xl">
          {APPS.map((app, index) => (
            <motion.span
              key={app.name}
              className={`grid size-14 place-items-center rounded-[28%] text-white ${app.color}`}
              initial={assemble ? { scale: 0 } : false}
              animate={{ scale: 1 }}
              transition={{ ...ENTER, delay: 1.7 + index * 0.1 }}
            >
              <svg width="60%" height="60%" viewBox="0 0 24 24" role="img" aria-label={app.name}>
                <path d={app.path} fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
              </svg>
            </motion.span>
          ))}
        </div>
      </motion.div>
    </div>
  );
}
