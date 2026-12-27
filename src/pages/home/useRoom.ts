import { type RefObject, useEffectEvent, useLayoutEffect, useRef } from 'react';
import { useKept } from '@/shared/visits/visit';

type Room<Part extends HTMLElement> = {
  ref: RefObject<Part | null>;
  /** How many cards fit beside each other. */
  room: number;
};

/** Counts how many cards of at least this width fit, also when the window changes. */
export function useRoom<Part extends HTMLElement>(card: number, gap: number): Room<Part> {
  const ref = useRef<Part>(null);
  // One is enough to give the row its height before it is measured. Who comes back finds
  // it as it was, so the keyboard can go on from its card.
  const [room, setRoom] = useKept(`room for ${card}`, 1);
  const resize = useEffectEvent(setRoom);

  useLayoutEffect(() => {
    const part = ref.current;
    if (part === null) {
      return;
    }
    const measure = () =>
      resize(Math.max(1, Math.floor((part.clientWidth + gap) / (card + gap))));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(part);
    return () => observer.disconnect();
  }, [card, gap]);

  return { ref, room };
}
