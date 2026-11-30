// Tipos de lo que usa la bienvenida; el componente es JavaScript.
export type FadeEffect = 'fade' | 'focus' | 'mist' | 'dissolve' | 'pixel' | 'develop';

declare const FadeContent: (props: {
  children: import('react').ReactNode;
  effect?: FadeEffect;
  blur?: boolean;
  duration?: number;
  delay?: number;
  trigger?: 'mount' | 'scroll';
  className?: string;
}) => import('react').ReactElement;

export default FadeContent;
