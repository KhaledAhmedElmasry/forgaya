import { createContext, use, useState } from 'react';

/** What a page was like when the viewer left it, for when they come back. */
export type Visit = {
  scrollTop: number;
  /** The link that was pressed, for the keyboard to go on from. */
  link: PressedLink | null;
  /** What the page itself keeps with `useKept`. */
  kept: Map<string, unknown>;
};

export type PressedLink = {
  address: string;
  /** Its place among the links of the page that lead there too. */
  index: number;
};

export const newVisit = (): Visit => ({ scrollTop: 0, link: null, kept: new Map() });

/** What a link tells the page it opens. */
export type LinkState = {
  /** It leads back, so the page opens as it was. Every other link opens it anew. */
  isBack?: boolean;
  /** The way back from the page goes to the search, and not to its shelf. */
  isFromSearch?: boolean;
};

export const VisitContext = createContext<Visit | null>(null);

/** Like `useState`, and still the same when the viewer comes back to the page. */
export function useKept<T>(name: string, first: T) {
  const visit = use(VisitContext);
  if (visit === null) {
    throw new Error('A page needs a VisitContext above it');
  }
  const [value, setValue] = useState<T>(() => {
    if (!visit.kept.has(name)) {
      visit.kept.set(name, first);
    }
    return visit.kept.get(name) as T;
  });
  const keep = (next: T) => {
    visit.kept.set(name, next);
    setValue(next);
  };
  return [value, keep] as const;
}
