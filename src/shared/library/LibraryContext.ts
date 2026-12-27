import { createContext, use, useSyncExternalStore } from 'react';
import type { LibraryStore } from './libraryStore';

export const LibraryContext = createContext<LibraryStore | null>(null);

function useStore() {
  const store = use(LibraryContext);
  if (store === null) {
    throw new Error('The library needs a LibraryContext above it');
  }
  return store;
}

/** The library, the work that runs on it, and what can be done with it. */
export function useLibrary() {
  const store = useStore();
  const state = useSyncExternalStore(store.subscribe, store.getState);
  return {
    ...state,
    scanAgain: store.scan,
    matchAgain: store.match,
    reload: store.reload,
    chooseFolders: store.choose,
    saveKey: store.saveKey,
    forgetKey: store.forgetKey,
    pick: store.pick,
    keepName: store.keepName,
  };
}

/**
 * The library alone, for what is drawn many times. The progress of the work comes
 * many times a second, and only `useLibrary` hears it.
 */
export function useSavedLibrary() {
  const store = useStore();
  return useSyncExternalStore(store.subscribe, () => store.getState().library);
}
