import { AnimatePresence, motion } from 'motion/react';
import { BACKGROUND } from '../background';

export type Option = 'blur' | 'motion' | 'contrast' | 'text';

export type Settings = { blur: number; stillness: boolean; contrast: boolean; largeText: boolean };

const ROWS = ['Wi-Fi', 'Bluetooth', 'Enfoque'];
const TILES = ['bg-tile-files', 'bg-tile-web', 'bg-tile-mail', 'bg-tile-music'];

/** Cristal sobre la foto: se ve cuánto se difumina lo de detrás. */
function Glass({ blur }: { blur: number }) {
  return (
    <div
      className="absolute inset-x-8 top-12 bottom-12 flex flex-col justify-center gap-1 rounded-[22px] border border-white/70 px-5"
      style={{ backdropFilter: `blur(${blur}px)`, backgroundColor: `rgb(255 255 255 / ${0.18 + blur * 0.012})` }}
    >
      <span className="text-[17px] font-bold">Centro de control</span>
      <span className="text-[13px]">Así se verá el cristal de tus paneles.</span>
    </div>
  );
}

/** Un Dock cuyos iconos saltan, o se quedan quietos. */
function Bounce({ still }: { still: boolean }) {
  return (
    <div className="absolute inset-x-0 bottom-5 flex justify-center">
      <div className="flex items-end gap-2 rounded-[20px] border border-white/70 bg-white/55 p-2 backdrop-blur-xl">
        {TILES.map((tile, index) => (
          <motion.span
            key={`${tile}-${still}`}
            className={`size-11 rounded-[28%] ${tile}`}
            animate={still ? { y: 0 } : { y: [0, -34, 0] }}
            transition={still ? { duration: 0 } : { duration: 0.7, delay: index * 0.16, repeat: Infinity, repeatDelay: 1.1 }}
          />
        ))}
      </div>
    </div>
  );
}

/** Lista de un panel: con más contraste, fondo sólido, bordes y texto negro. */
function Panel({ contrast, largeText }: { contrast: boolean; largeText: boolean }) {
  const surface = contrast ? 'border-2 border-black bg-white text-black' : 'border border-white/70 bg-white/55 text-ink backdrop-blur-xl';
  return (
    <div className={`absolute inset-x-10 top-1/2 -translate-y-1/2 rounded-[18px] p-1.5 transition-colors ${surface}`}>
      {ROWS.map((row, index) => (
        <div
          key={row}
          className={`flex items-center justify-between px-3 py-2 transition-[font-size] ${largeText ? 'text-[19px]' : 'text-[13px]'} ${
            contrast && index > 0 ? 'border-t border-black' : ''
          }`}
        >
          <span>{row}</span>
          <span className={contrast ? 'font-semibold' : 'text-ink-soft'}>Activado</span>
        </div>
      ))}
    </div>
  );
}

/** Escritorio en miniatura que enseña la opción que se está tocando. */
export function AccessibilityPreview({ active, settings }: { active: Option; settings: Settings }) {
  const scene = active === 'blur' ? 'blur' : active === 'motion' ? 'motion' : 'panel';
  return (
    <div className="relative h-[250px] overflow-hidden rounded-[16px]">
      <img className="absolute inset-0 size-full object-cover object-bottom" src={BACKGROUND} alt="" />
      <AnimatePresence initial={false}>
        <motion.div key={scene} className="absolute inset-0" initial={{ opacity: 0 }} animate={{ opacity: 1 }} exit={{ opacity: 0 }}>
          {scene === 'blur' && <Glass blur={settings.blur} />}
          {scene === 'motion' && <Bounce still={settings.stillness} />}
          {scene === 'panel' && <Panel contrast={settings.contrast} largeText={settings.largeText} />}
        </motion.div>
      </AnimatePresence>
    </div>
  );
}
