import { useState } from 'react';
import { type Location, useNavigate } from 'react-router';
import type { LinkState } from '@/shared/visits/visit';

const BACK: LinkState = { isBack: true };

type Search = {
  text: string;
  /** The page that was open before the first letter. */
  from: string;
  /** Its page is on its way, or open. */
  isOpen: boolean;
};

/**
 * What is searched for, and what stands in the search bar. The first letter opens the page of
 * the search, and an empty bar leads back to the page before it.
 */
export function useSearch({ pathname, search: query }: Location) {
  const navigate = useNavigate();
  const [{ text, from, isOpen }, change] = useState<Search>({
    text: '',
    from: '/',
    isOpen: false,
  });
  const isHere = pathname === '/search';
  const [wasHere, setWasHere] = useState(isHere);

  if (isHere !== wasHere) {
    setWasHere(isHere);
    // The letters stay for the way back, but another page has an empty bar.
    change({ text, from, isOpen: isHere });
  }

  const type = (next: string) => {
    const isEmpty = next.trim() === '';
    if (isOpen && isEmpty) {
      change({ text, from, isOpen: false });
      navigate(from, { replace: true, state: BACK });
    } else if (isOpen) {
      change({ text: next, from, isOpen });
    } else if (!isEmpty) {
      change({ text: next, from: isHere ? from : `${pathname}${query}`, isOpen: true });
      navigate('/search');
    }
  };

  return { found: text, typed: isOpen ? text : '', type };
}
