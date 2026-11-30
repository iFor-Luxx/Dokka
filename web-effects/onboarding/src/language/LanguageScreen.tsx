import { useChoice } from '../choices';
import { SetupScreen } from '../setup/SetupScreen';
import { Segmented } from '../setup/Segmented';

const LANGUAGES = ['Español', 'English', 'Português'];
const GLOBE =
  'M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM3 12h18M12 3c2.5 2.5 3.6 5.5 3.6 9s-1.1 6.5-3.6 9c-2.5-2.5-3.6-5.5-3.6-9s1.1-6.5 3.6-9Z';

/**
 * Segundo paso: idioma y región. La hora y la semana se aplican a Dokka; el
 * idioma todavía no. Nada cambia Windows.
 */
export function LanguageScreen({ onContinue }: { onContinue: () => void }) {
  const [language, setLanguage] = useChoice('language');
  const [clock, setClock] = useChoice('clock');
  const [week, setWeek] = useChoice('week');

  return (
    <SetupScreen
      step={2}
      title="Idioma y región"
      subtitle="Así verás la hora y el calendario."
      icon={GLOBE}
      onContinue={onContinue}
    >
      {/* Filas concéntricas con el grupo: 16 fuera, 6 de aire y 10 dentro. */}
      <div className="flex flex-col gap-0.5 rounded-[16px] bg-group p-1.5" role="radiogroup" aria-label="Idioma">
        {LANGUAGES.map((name, index) => (
          <button
            key={name}
            type="button"
            role="radio"
            aria-checked={index === language}
            onClick={() => setLanguage(index)}
            className="flex h-11 cursor-pointer items-center justify-between rounded-[10px] px-3 aria-checked:bg-white aria-checked:shadow-chip"
          >
            {name}
            <svg
              width="16"
              height="16"
              viewBox="0 0 16 16"
              aria-hidden="true"
              className={`text-accent ${index === language ? 'opacity-100' : 'opacity-0'}`}
            >
              <path
                d="M3 8.5l3.5 3.5L13 4.5"
                fill="none"
                stroke="currentColor"
                strokeWidth="2"
                strokeLinecap="round"
                strokeLinejoin="round"
              />
            </svg>
          </button>
        ))}
      </div>

      <div className="divide-y divide-line rounded-[16px] bg-group px-1.5">
        <Segmented label="Formato de hora" options={['14:30', '2:30 p. m.']} selected={clock} onSelect={setClock} />
        <Segmented label="La semana empieza" options={['Lunes', 'Domingo']} selected={week} onSelect={setWeek} />
      </div>
    </SetupScreen>
  );
}
