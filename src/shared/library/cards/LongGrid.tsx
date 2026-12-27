import { type ReactNode, use, useDeferredValue } from 'react';
import { VisitContext } from '@/shared/visits/visit';
import { CardGrid } from './CardGrid';

/** More than a large screen shows at once. */
const FIRST = 120;

type LongGridProps<Item> = {
  items: Item[];
  children: (item: Item) => ReactNode;
};

/**
 * A shelf that can hold thousands. The first cards show at once and the rest a moment
 * later, so nobody waits for what is far below. Who comes back gets all of them at once,
 * because the page goes to where it was.
 */
export function LongGrid<Item>({ items, children }: LongGridProps<Item>) {
  const visit = use(VisitContext);
  const isBack = visit !== null && (visit.scrollTop > 0 || visit.link !== null);
  const shown = useDeferredValue(items, isBack ? items : items.slice(0, FIRST));

  return <CardGrid>{shown.map(children)}</CardGrid>;
}
