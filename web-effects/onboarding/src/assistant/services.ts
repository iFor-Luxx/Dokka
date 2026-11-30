/**
 * Las IA que se pueden elegir y dónde se consigue cada una. `local` corre en el
 * equipo y se pide una dirección en vez de una clave. `sample` enseña cómo
 * empieza su clave.
 */
export const SERVICES = [
  { name: 'Claude', sample: 'sk-ant-...', maker: 'Anthropic', local: false, help: 'https://console.anthropic.com/settings/keys' },
  { name: 'ChatGPT', sample: 'sk-proj-...', maker: 'OpenAI', local: false, help: 'https://platform.openai.com/api-keys' },
  { name: 'Gemini', sample: 'AQ.Ab...', maker: 'Google', local: false, help: 'https://aistudio.google.com/apikey' },
  { name: 'En mi PC', sample: 'http://localhost:11434', maker: 'Ollama', local: true, help: 'https://ollama.com/download' },
];

export const LOCAL_ADDRESS = 'http://localhost:11434';
