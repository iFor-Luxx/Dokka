import { motion, useReducedMotion } from 'motion/react';

const SPOKES = Array.from({ length: 12 }, (_, index) => index);

/** Rueda de espera de radios, como la de macOS: gira a saltos de un radio. */
export function Spinner() {
  const still = useReducedMotion() ?? false;
  return (
    <motion.svg
      width="48"
      height="48"
      viewBox="0 0 48 48"
      className="text-ink-soft"
      aria-hidden="true"
      animate={still ? { rotate: 0 } : { rotate: 360 }}
      transition={still ? { duration: 0 } : { duration: 1, repeat: Infinity, ease: (t) => Math.floor(t * 12) / 12 }}
    >
      {SPOKES.map((spoke) => (
        <rect
          key={spoke}
          x="22"
          y="3"
          width="4"
          height="12"
          rx="2"
          fill="currentColor"
          opacity={0.15 + (spoke / 12) * 0.85}
          transform={`rotate(${spoke * 30} 24 24)`}
        />
      ))}
    </motion.svg>
  );
}
