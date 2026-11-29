import '@fontsource/pacifico/400.css';
import { StrictMode, useState } from 'react';
import { createRoot } from 'react-dom/client';

import { Hello } from './hola/Hello';
import './theme.css';

function App() {
  // Cambiar la clave vuelve a empezar la secuencia desde el principio.
  const [run, setRun] = useState(0);
  return (
    <>
      <Hello key={run} />
      {import.meta.env.DEV && (
        <button type="button" className="fixed right-4 bottom-4 cursor-pointer rounded-full bg-replay px-3.5 py-2 text-[13px] text-white" onClick={() => setRun(run + 1)}>
          Repetir
        </button>
      )}
    </>
  );
}

const root = document.getElementById('root');
if (root) {
  createRoot(root).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
