/**
 * Letra de prueba que solo existe en este equipo (`local-fonts/`, fuera de git).
 * No tiene licencia para repartirse: se carga en desarrollo y, dentro de Dokka,
 * solo si alguien copió el archivo a mano junto a las páginas. Sin él, Borel.
 */
import { IN_DOKKA } from '../background';

export const LOCAL_FAMILY = 'Dokka Local Hello';

if (import.meta.env.DEV || IN_DOKKA) {
  const face = new FontFace(LOCAL_FAMILY, 'url(/local-fonts/MacintoshSkeletalFilled.woff)');
  // Si el archivo no está, queda sin registrar y se ve Borel.
  document.fonts.add(face);
  face.load().catch(() => document.fonts.delete(face));
}
