/**
 * Letra de prueba que solo existe en este equipo (`local-fonts/`, fuera de git).
 * No tiene licencia para repartirse: solo se carga en desarrollo, la versión
 * compilada usa Borel.
 */
export const LOCAL_FAMILY = 'Dokka Local Hello';

if (import.meta.env.DEV) {
  const face = new FontFace(LOCAL_FAMILY, 'url(/local-fonts/MacintoshSkeletalFilled.woff)');
  // Si el archivo no está, queda sin registrar y se ve Borel.
  document.fonts.add(face);
  face.load().catch(() => document.fonts.delete(face));
}
