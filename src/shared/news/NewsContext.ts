import { createContext, use, useSyncExternalStore } from 'react';
import type { NewsStore } from './newsStore';

export const NewsContext = createContext<NewsStore | null>(null);

/** New episodes that TrackIt tells of, and what can be done with them. */
export function useNews() {
  const store = use(NewsContext);
  if (store === null) {
    throw new Error('The news need a NewsContext above them');
  }
  const state = useSyncExternalStore(store.subscribe, store.getState);
  return {
    ...state,
    markRead: store.markRead,
    remove: store.remove,
    switchSeries: store.switchSeries,
    showOnDesktop: store.showOnDesktop,
  };
}
