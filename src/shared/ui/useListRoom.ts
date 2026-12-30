import { type RefObject, useLayoutEffect, useState } from 'react';

type Room = {
  /** Whether the list opens over its button, and not under it. */
  isAbove: boolean;
  /** How high the list can be. */
  height: number;
};

/** The space between the list and the button, and between the list and the edge. */
const GAP = 8;
/** A list of many seasons scrolls. */
const HIGHEST = 384;

/**
 * Where a list has room in the part of the window that scrolls. That part ends above the
 * bar of what plays, so the list is never under it.
 */
export function useListRoom(
  button: RefObject<HTMLElement | null>,
  list: RefObject<HTMLElement | null>,
  isOpen: boolean,
): Room {
  const [room, setRoom] = useState<Room>({ isAbove: false, height: HIGHEST });

  useLayoutEffect(() => {
    const page = button.current?.closest('main');
    if (!isOpen || !page) {
      return;
    }
    const measure = () => {
      if (button.current === null || list.current === null) {
        return;
      }
      const edge = page.getBoundingClientRect();
      const { top, bottom } = button.current.getBoundingClientRect();
      const above = top - edge.top - 2 * GAP;
      const below = edge.bottom - bottom - 2 * GAP;
      const wanted = Math.min(list.current.scrollHeight, HIGHEST);
      const isAbove = below < wanted && above > below;
      setRoom({ isAbove, height: Math.min(HIGHEST, isAbove ? above : below) });
    };
    measure();
    // The window can get smaller, and the bar can come, while the list is open.
    const watcher = new ResizeObserver(measure);
    watcher.observe(page);
    return () => watcher.disconnect();
  }, [button, list, isOpen]);

  return room;
}
