import { AnimatePresence, motion } from 'motion/react';
import { useState } from 'react';

import { POLICIES } from './policies';

/** Cuántos apartados se ven antes de cortar. */
const PREVIEW = 3;
/** Alto de una línea de texto (`leading-[18px]`). */
const LINE = 18;
const GROW = { duration: 0.45, ease: [0.4, 0, 0.2, 1] as const };

type Policy = (typeof POLICIES)[number];

function Heading({ policy }: { policy: Policy }) {
  return <h2 className="m-0 text-[13px] font-semibold">{policy.title}</h2>;
}

const TEXT = 'mt-0.5 mb-0 text-[12px] leading-[18px] text-ink-soft';

/**
 * Las condiciones: el principio, cortado con puntos suspensivos, y el resto al
 * desplegar. Todo crece y encoge con su altura, sin saltos.
 */
export function PolicyList({ open }: { open: boolean }) {
  // Los «…» vuelven cuando termina de recogerse, no antes: evita el parpadeo.
  const [collapsed, setCollapsed] = useState(!open);
  if (open && collapsed) setCollapsed(false);
  const last = POLICIES[PREVIEW - 1];

  return (
    <div>
      {POLICIES.slice(0, PREVIEW - 1).map((policy) => (
        <section key={policy.title} className="pb-3">
          <Heading policy={policy} />
          <p className={TEXT}>{policy.text}</p>
        </section>
      ))}

      <section className="pb-3">
        <Heading policy={last} />
        <motion.div
          className="mt-0.5 overflow-hidden"
          initial={false}
          animate={{ height: open ? 'auto' : LINE }}
          transition={GROW}
          onAnimationComplete={() => setCollapsed(!open)}
        >
          <p className={`${TEXT} !mt-0 ${collapsed ? 'line-clamp-1' : ''}`}>{last.text}</p>
        </motion.div>
      </section>

      <AnimatePresence initial={false}>
        {open && (
          <motion.div
            className="overflow-hidden"
            initial={{ height: 0, opacity: 0 }}
            animate={{ height: 'auto', opacity: 1 }}
            exit={{ height: 0, opacity: 0 }}
            transition={GROW}
          >
            {POLICIES.slice(PREVIEW).map((policy) => (
              <section key={policy.title} className="pb-3">
                <Heading policy={policy} />
                <p className={TEXT}>{policy.text}</p>
              </section>
            ))}
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  );
}
