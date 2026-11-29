/** Tiempos de la pantalla "Hola", en segundos. Un solo sitio para ajustarlos. */
import { LOCAL_FAMILY } from './localFont';

export const WINDOWS_LEAVE = 0.9;
export const BLUR_DELAY = 0.8;
export const BLUR_SECONDS = 2.8;
export const BLUR_PIXELS = 34;

/** Cuánto se queda quieto cada saludo. */
export const STAY_SECONDS = 3.0;

/** Cambio de texto: cada letra entra desde un desenfoque, una tras otra. */
export const FLIP_STAGGER = 0.07;
export const FLIP_LETTER_SECONDS = 0.7;
export const FLIP_BLUR = 18;
export const LEAVE_SECONDS = 0.7;

// Solo alfabetos que trae la fuente (latino y vietnamita).
// Todo en minúscula, como el saludo de macOS.
export const GREETINGS = [
  'hola',
  'hello',
  'bonjour',
  'ciao',
  'olá',
  'hallo',
  'aloha',
  'hej',
  'salut',
  'merhaba',
  'cześć',
  'xin chào',
  'namaste',
  'ahoj',
  'jambo',
  'kamusta',
  'allin punchaw',
];

// La primera es la de prueba local (ver localFont.ts); si no está, Borel.
export const FONT_FAMILY = `'${LOCAL_FAMILY}', Borel`;
export const FONT_SIZE = 'clamp(5rem, 14vw, 11rem)';
export const LINE_HEIGHT = 1.5;

/** Aspecto de cristal: ancho del bisel y blancura del relleno. */
export const BEVEL = 10;
export const GLASS_TINT = 0.34;
