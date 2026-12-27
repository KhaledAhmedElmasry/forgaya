import { useState } from 'react';
import { useParams, useSearchParams } from 'react-router';
import type { Movie, Series, TitleKind } from '@/shared/bridge/library';
import { useSavedLibrary } from './LibraryContext';
import { findTitle, findWithFileOf } from './titles';

type OpenTitle = {
  /** `undefined` until the library is there, and `null` when it has no such title. */
  title: Movie | Series | null | undefined;
  /** The title that has its files now, if it was here and is gone. */
  movedTo?: Movie | Series | undefined;
};

/**
 * The title that the address of the page names. When a match shows that it is the same
 * as another, the two become one, and that can go by the name of the other.
 */
export function useOpenTitle(kind: TitleKind): OpenTitle {
  const { name = '' } = useParams();
  const [search] = useSearchParams();
  const library = useSavedLibrary();
  const [shown, setShown] = useState<Movie | Series | null>(null);

  if (!library) {
    return { title: library };
  }
  const year = search.get('year');
  const key = { kind, name, year: year === null ? null : Number(year) };
  const title = findTitle(library, key);
  if (title === undefined) {
    return { title: null, movedTo: shown ? findWithFileOf(library, shown) : undefined };
  }
  if (title !== shown) {
    setShown(title);
  }
  return { title };
}
