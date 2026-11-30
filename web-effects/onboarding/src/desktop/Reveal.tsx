import { motion, type TargetAndTransition } from 'motion/react';
import type { ReactNode } from 'react';

import FadeContent, { type FadeEffect } from '../components/react-bits/FadeContent';

type OwnEffect = 'blur' | 'circle' | 'zoom' | 'curtain' | 'assemble';
export type Effect = FadeEffect | OwnEffect;

/** Los seis primeros son de FadeContent; el resto, propios. */
export const EFFECTS: { effect: Effect; name: string }[] = [
  { effect: 'focus', name: 'Enfoque' },
  { effect: 'mist', name: 'Niebla' },
  { effect: 'dissolve', name: 'Disolver' },
  { effect: 'pixel', name: 'Píxeles' },
  { effect: 'develop', name: 'Revelado' },
  { effect: 'fade', name: 'Suave' },
  { effect: 'blur', name: 'Suave borroso' },
  { effect: 'circle', name: 'Círculo' },
  { effect: 'zoom', name: 'Acercar' },
  { effect: 'curtain', name: 'Cortina' },
  { effect: 'assemble', name: 'Armarse' },
];

/** De dónde parte y a dónde llega cada efecto propio de pantalla entera. */
const OWN: Record<'circle' | 'zoom' | 'curtain', { from: TargetAndTransition; to: TargetAndTransition }> = {
  circle: { from: { clipPath: 'circle(0% at 50% 50%)' }, to: { clipPath: 'circle(75% at 50% 50%)' } },
  zoom: { from: { opacity: 0, scale: 1.25 }, to: { opacity: 1, scale: 1 } },
  curtain: { from: { clipPath: 'inset(0% 50% 0% 50%)' }, to: { clipPath: 'inset(0% 0% 0% 0%)' } },
};

/** Hace aparecer el escritorio con el efecto elegido. */
export function Reveal({ effect, children }: { effect: Effect; children: ReactNode }) {
  // «Armarse» lo anima el propio escritorio, pieza por pieza.
  if (effect === 'circle' || effect === 'zoom' || effect === 'curtain') {
    return (
      <motion.div
        className="absolute inset-0"
        initial={OWN[effect].from}
        animate={OWN[effect].to}
        transition={{ delay: 0.3, duration: 1.6, ease: [0.65, 0, 0.35, 1] }}
      >
        {children}
      </motion.div>
    );
  }
  if (effect === 'assemble') return <div className="absolute inset-0">{children}</div>;
  return (
    <FadeContent
      effect={effect === 'blur' ? 'fade' : effect}
      blur={effect === 'blur'}
      trigger="mount"
      duration={2.2}
      delay={0.3}
      className="absolute inset-0"
    >
      {children}
    </FadeContent>
  );
}
