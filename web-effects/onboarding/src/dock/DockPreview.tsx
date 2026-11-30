import { useState } from 'react';
import { BACKGROUND } from '../background';

export type DockPosition = 'left' | 'bottom' | 'right';

export const APPS = [
  { name: 'Archivos', color: 'bg-tile-files', path: 'M3 7h6l2 2h10v10H3z' },
  { name: 'Navegador', color: 'bg-tile-web', path: 'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18' },
  { name: 'Correo', color: 'bg-tile-mail', path: 'M3 6h18v12H3zM3 7l9 7 9-7' },
  { name: 'Música', color: 'bg-tile-music', path: 'M9 18V6l10-2v12M9 18a3 2 0 1 1-6 0 3 2 0 0 1 6 0ZM19 16a3 2 0 1 1-6 0 3 2 0 0 1 6 0Z' },
  { name: 'Ajustes', color: 'bg-tile-settings', path: 'M4 8h10M18 8h2M4 16h2M10 16h10M16 6v4M8 14v4' },
];

const PLACE: Record<DockPosition, string> = {
  bottom: 'inset-x-0 bottom-2.5 justify-center',
  left: 'inset-y-0 left-2.5 items-center',
  right: 'inset-y-0 right-2.5 items-center',
};
/** Hacia dónde crecen los iconos: siempre alejándose del borde. */
const GROW: Record<DockPosition, string> = {
  bottom: 'items-end',
  left: 'flex-col items-start',
  right: 'flex-col items-end',
};

type Props = { position: DockPosition; size: number; magnify: boolean };

/** Escritorio en miniatura con el Dock tal como quedaría. */
export function DockPreview({ position, size, magnify }: Props) {
  const [over, setOver] = useState(-1);
  const extra = (index: number) => {
    if (!magnify || over < 0) return 0;
    const away = Math.abs(index - over);
    return away === 0 ? size * 0.5 : away === 1 ? size * 0.22 : 0;
  };

  return (
    <div className="relative h-[250px] overflow-hidden rounded-[16px]">
      <img className="absolute inset-0 size-full object-cover" src={BACKGROUND} alt="" />
      <div className={`absolute flex ${PLACE[position]}`}>
        {/* Concéntrico: iconos con radio 28 % y 7 de aire alrededor. */}
        <div
          className={`flex gap-1.5 rounded-[18px] border border-white/70 bg-white/50 p-[7px] backdrop-blur-xl ${GROW[position]}`}
          onMouseLeave={() => setOver(-1)}
        >
          {APPS.map((app, index) => (
            <span
              key={app.name}
              className={`grid shrink-0 place-items-center rounded-[28%] text-white transition-[width,height] duration-150 ${app.color}`}
              style={{ width: size + extra(index), height: size + extra(index) }}
              onMouseEnter={() => setOver(index)}
            >
              <svg width="60%" height="60%" viewBox="0 0 24 24" role="img" aria-label={app.name}>
                <path d={app.path} fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" />
              </svg>
            </span>
          ))}
        </div>
      </div>
    </div>
  );
}
