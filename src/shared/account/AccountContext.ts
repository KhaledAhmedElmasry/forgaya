import { createContext, use, useSyncExternalStore } from 'react';
import type { AccountStore } from './accountStore';

export const AccountContext = createContext<AccountStore | null>(null);

/** The account on TrackIt, and what can be done with it. */
export function useAccount() {
  const store = use(AccountContext);
  if (store === null) {
    throw new Error('The account needs an AccountContext above it');
  }
  const state = useSyncExternalStore(store.subscribe, store.getState);
  return {
    ...state,
    askAgain: store.open,
    signIn: store.signIn,
    stopSigningIn: store.stopSigningIn,
    newCodes: store.newCodes,
    codesAreSaved: store.codesAreSaved,
    stay: store.stay,
    closeAnyway: store.closeAnyway,
    answerJoining: store.answerJoining,
    signOut: store.signOut,
    syncNow: store.syncNow,
  };
}
