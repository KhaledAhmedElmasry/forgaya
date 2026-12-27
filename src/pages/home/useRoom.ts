import { type RefObject, useLayoutEffect, useRef, useState } from 'react';

type Room<Part extends HTMLElement> = {
  ref: RefObject<Part | null>;
  /** How many cards fit beside each other. */
  room: number;
};

/** Counts how many cards of at least this width fit, also when the window changes. */
export function useRoom<Part extends HTMLElement>(card: number, gap: number): Room<Part> {
  const ref = useRef<Part>(null);
  // One is enough to give the row its height before it is measured.
  const [room, setRoom] = useState(1);

  useLayoutEffect(() => {
    const part = ref.current;
    if (part === null) {
      return;
    }
    const measure = () =>
      setRoom(Math.max(1, Math.floor((part.clientWidth + gap) / (card + gap))));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(part);
    return () => observer.disconnect();
  }, [card, gap]);

  return { ref, room };
}
