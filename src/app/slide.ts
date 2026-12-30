/** Where a page comes in from. `forward` is from the right. */
export type Slide = 'forward' | 'back' | 'still';

const SEARCH = '/search';

/** The parts of the app, in the order of the sidebar. */
const PARTS = ['', 'movies', 'series', 'notifications', 'settings'];

const partsOf = (path: string) =>
  // The folders are chosen from Settings.
  (path === '/folders' ? '/settings/folders' : path)
    .split('/')
    .filter((part) => part !== '');

/**
 * Tells how one page follows another, by their paths. A later part of the sidebar and a page
 * inside another come from the right, and the way back from the left. The search opens while
 * the viewer types, so nothing moves then.
 */
export function slideBetween(from: string, to: string): Slide {
  const [here, there] = [partsOf(from), partsOf(to)];
  const isShelf = there.length < 2;

  if (from === SEARCH || to === SEARCH) {
    const other = from === SEARCH ? there : here;
    if (other.length < 2) {
      return 'still';
    }
    return from === SEARCH ? 'forward' : 'back';
  }
  const [before, after] = [here, there].map(([part = '']) => PARTS.indexOf(part));
  if (before !== after) {
    return (after ?? 0) > (before ?? 0) ? 'forward' : 'back';
  }
  return isShelf || there.length < here.length ? 'back' : 'forward';
}
