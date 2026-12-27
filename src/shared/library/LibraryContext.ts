import { createContext, use, useSyncExternalStore } from 'react';
import type { LibraryStore } from './libraryStore';

export const LibraryContext = createContext<LibraryStore | null>(null);

/** The library, the work that runs on it, and what can be done with it. */
export function useLibrary() {
  const store = use(LibraryContext);
  if (store === null) {
    throw new Error('useLibrary needs a LibraryContext above it');
  }
  const state = useSyncExternalStore(store.subscribe, store.getState);
  return {
    ...state,
    scanAgain: store.scan,
    matchAgain: store.match,
    chooseFolders: store.choose,
    saveKey: store.saveKey,
    forgetKey: store.forgetKey,
    pick: store.pick,
    keepName: store.keepName,
  };
}
