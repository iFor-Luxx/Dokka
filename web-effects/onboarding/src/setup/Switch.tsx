type Props = { label: string; on: boolean; onToggle: () => void };

/** Fila entera pulsable con su interruptor en cápsula a la derecha. */
export function Switch({ label, on, onToggle }: Props) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      onClick={onToggle}
      className="group flex h-12 w-full cursor-pointer items-center justify-between px-3"
    >
      {label}
      <span className="flex h-6 w-11 rounded-full bg-switch-off p-0.5 transition-colors group-aria-checked:bg-switch-on">
        <span className="size-5 rounded-full bg-white shadow-chip transition-transform group-aria-checked:translate-x-5" />
      </span>
    </button>
  );
}
