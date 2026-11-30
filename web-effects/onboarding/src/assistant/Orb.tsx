import { motion, useReducedMotion } from 'motion/react';

/** Manchas de color que giran dentro de la esfera, cada una a su ritmo. */
const SWIRLS = [
  { look: 'bg-conic from-orb-blue via-orb-cyan to-orb-blue', seconds: 9, turn: 360 },
  { look: 'bg-radial-[at_30%_30%] from-orb-violet to-transparent to-65%', seconds: 6, turn: -360 },
  { look: 'bg-radial-[at_70%_75%] from-orb-pink to-transparent to-60%', seconds: 4.5, turn: 360 },
];

/** La cara de Dokka: viva si está activado, quieta y gris si no. */
export function Orb({ awake }: { awake: boolean }) {
  const still = useReducedMotion() ?? false;
  const moving = awake && !still;
  return (
    <motion.div
      className="relative size-28 overflow-hidden rounded-full shadow-orb transition-[filter] duration-500"
      style={{ filter: awake ? 'saturate(1)' : 'saturate(0.1)' }}
      animate={moving ? { scale: [1, 1.05, 1] } : { scale: 1 }}
      transition={moving ? { duration: 3.2, repeat: Infinity, ease: 'easeInOut' } : { duration: 0.4 }}
      aria-hidden="true"
    >
      {SWIRLS.map((swirl) => (
        <motion.span
          key={swirl.look}
          className={`absolute -inset-3 rounded-full blur-md ${swirl.look}`}
          animate={moving ? { rotate: swirl.turn } : { rotate: 0 }}
          transition={moving ? { duration: swirl.seconds, repeat: Infinity, ease: 'linear' } : { duration: 0.6 }}
        />
      ))}
      {/* Brillo de cristal por encima. */}
      <span className="absolute inset-0 rounded-full border border-white/60 bg-radial-[at_35%_22%] from-white/70 to-transparent to-45%" />
    </motion.div>
  );
}
