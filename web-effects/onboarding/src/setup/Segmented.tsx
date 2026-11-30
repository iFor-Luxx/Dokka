type Props = {
  label: string;
  options: string[];
  selected: number;
  onSelect: (index: number) => void;
};

/** Fila con dos o más opciones a la derecha, al estilo de Ajustes. */
export function Segmented({ label, options, selected, onSelect }: Props) {
  return (
    <div className="flex h-12 items-center justify-between px-3">
      <span>{label}</span>
      <div className="flex gap-0.5 rounded-full bg-black/6 p-0.5" role="group" aria-label={label}>
        {options.map((option, index) => (
          <button
            key={option}
            type="button"
            aria-pressed={index === selected}
            onClick={() => onSelect(index)}
            className="h-7 cursor-pointer rounded-full px-3 text-[13px] aria-pressed:bg-white aria-pressed:shadow-chip"
          >
            {option}
          </button>
        ))}
      </div>
    </div>
  );
}
