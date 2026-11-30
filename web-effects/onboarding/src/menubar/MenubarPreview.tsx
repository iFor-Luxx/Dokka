import { AnimatePresence, motion } from 'motion/react';
import { BACKGROUND } from '../background';

/** Iconos que se pueden quitar, en el orden de la barra de Dokka. */
export const BAR_ITEMS = [
  { id: 'battery', name: 'Batería', path: 'M3 8h15a1 1 0 0 1 1 1v6a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V9a1 1 0 0 1 1-1ZM22 10.5v3M5 11v2M8 11v2M11 11v2' },
  { id: 'volume', name: 'Sonido', path: 'M4 9h4l5-4v14l-5-4H4ZM16.5 9a4.5 4.5 0 0 1 0 6' },
  { id: 'network', name: 'Red', path: 'M3 9.5c5-4.7 13-4.7 18 0M6.5 13c3-2.7 8-2.7 11 0M10 16.5c1.2-1 2.8-1 4 0' },
  { id: 'search', name: 'Buscar', path: 'M10.5 4.5a6 6 0 1 0 0 12 6 6 0 0 0 0-12ZM15 15l4.5 4.5' },
];

/** Parte alta de un escritorio en miniatura con la barra tal como quedaría. */
export function MenubarPreview({ shown }: { shown: string[] }) {
  return (
    <div className="relative h-[220px] overflow-hidden rounded-[16px]">
      {/* Anclada arriba y a la derecha: es donde viven los iconos. */}
      <img className="absolute inset-0 size-full object-cover object-top" src={BACKGROUND} alt="" />
      <div className="absolute inset-x-0 top-0 flex h-8 items-center justify-between bg-white/55 px-3 text-[13px] font-medium backdrop-blur-xl">
        <span className="font-bold">Explorador</span>
        <div className="flex items-center gap-3">
          <AnimatePresence initial={false}>
            {BAR_ITEMS.filter((item) => shown.includes(item.id)).map((item) => (
              <motion.svg
                key={item.id}
                layout
                initial={{ opacity: 0, scale: 0.6 }}
                animate={{ opacity: 1, scale: 1 }}
                exit={{ opacity: 0, scale: 0.6 }}
                width="17"
                height="17"
                viewBox="0 0 24 24"
                role="img"
                aria-label={item.name}
              >
                <path d={item.path} fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" />
              </motion.svg>
            ))}
          </AnimatePresence>
          <span>14:00</span>
        </div>
      </div>
    </div>
  );
}
