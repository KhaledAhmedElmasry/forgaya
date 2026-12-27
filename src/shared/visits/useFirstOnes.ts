import { use, useDeferredValue } from 'react';
import { VisitContext } from './visit';

/**
 * Gives the first items of a long list at once and all of them a moment later, so nobody
 * waits for what is far below. Who comes back gets all of them at once, because the page
 * goes to where it was.
 */
export function useFirstOnes<Item>(items: Item[], first: number): Item[] {
  const visit = use(VisitContext);
  const isBack = visit !== null && (visit.scrollTop > 0 || visit.link !== null);
  // Only their number waits. A change in one of them shows at once.
  const count = useDeferredValue(items.length, isBack ? items.length : first);

  return items.slice(0, count);
}
