import { createContext, use, useSyncExternalStore } from 'react';
import type { LibraryStore } from './libraryStore';

export const LibraryContext = createContext<LibraryStore | null>(null);

/** The library, the scan that runs or ran last, and what can be done with them. */
export function useLibrary() {
  const store = use(LibraryContext);
  if (store === null) {
    throw new Error('useLibrary needs a LibraryContext above it');
  }
  const state = useSyncExternalStore(store.subscribe, store.getState);
  return { ...state, startScan: store.scan, chooseFolders: store.choose };
}
