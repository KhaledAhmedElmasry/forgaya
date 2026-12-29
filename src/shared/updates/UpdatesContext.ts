import { createContext, use, useSyncExternalStore } from 'react';
import type { UpdatesStore } from './updatesStore';

export const UpdatesContext = createContext<UpdatesStore | null>(null);

/** Newer versions of Forgaya, and what can be done with them. */
export function useUpdates() {
  const store = use(UpdatesContext);
  if (store === null) {
    throw new Error('Updates need an UpdatesContext above them');
  }
  const state = useSyncExternalStore(store.subscribe, store.getState);
  return { ...state, look: store.look, later: store.later, install: store.install };
}
