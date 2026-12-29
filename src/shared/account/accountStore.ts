import {
  type Account,
  type AccountEvent,
  answerJoining,
  closeWithoutCodes,
  codesAreSaved,
  followAccount,
  newCodes,
  signIn,
  signOut,
  signUp,
  syncNow,
} from '@/shared/bridge/account';
import { type Problem, problemFrom } from '@/shared/bridge/library';
import type { LibraryStore } from '@/shared/library/libraryStore';

export type AccountState = {
  /** `undefined` until Rust answers. */
  account: Account | undefined;
  /** Why Rust could not say which account there is. */
  problem: Problem | null;
  /** The viewer sent the form, and waits for what comes of it. */
  isSigning: boolean;
  /**
   * The recovery codes that were just made, until the viewer has saved them. They come
   * only once, so they have to stay when another page opens.
   */
  codes: string[] | null;
  /** The viewer closes the window, and would lose codes. They have to say what they want. */
  isClosing: boolean;
};

export type AccountStore = ReturnType<typeof createAccountStore>;

/** Has the window ask before the page is loaded anew, as F5 does. */
const askBeforeLeaving = (event: Event) => event.preventDefault();

/** The account on TrackIt, for all the pages. The library follows what it brings. */
export function createAccountStore(library: LibraryStore) {
  let state: AccountState = {
    account: undefined,
    problem: null,
    isSigning: false,
    codes: null,
    isClosing: false,
  };
  const listeners = new Set<() => void>();

  const change = (changes: Partial<AccountState>) => {
    state = { ...state, ...changes };
    for (const listener of listeners) {
      listener();
    }
  };

  /** Codes are on their way. For those of a new account the form has to wait too. */
  let coming: 'withAccount' | 'alone' | null = null;

  /** Has codes made, and keeps them until the viewer has saved them. */
  const makeCodes = async (from: typeof coming, ask: () => Promise<string[]>) => {
    coming = from;
    try {
      const codes = await ask();
      window.addEventListener('beforeunload', askBeforeLeaving);
      change({ codes, isSigning: false });
    } catch (thrown) {
      change({ isClosing: false });
      throw thrown;
    } finally {
      coming = null;
    }
  };

  /** Rust hears it too, because the window asks there before it closes. */
  const forgetCodes = () => {
    window.removeEventListener('beforeunload', askBeforeLeaving);
    change({ codes: null, isClosing: false });
  };

  const hear = (event: AccountEvent) => {
    if (event.kind === 'libraryChanged') {
      // Nobody asked for this, so nobody is told that it failed. What shows is still right.
      library.reload().catch(() => {});
      return;
    }
    if (event.kind === 'askBeforeClosing') {
      if (state.codes !== null || coming !== null) {
        change({ isClosing: true });
      } else {
        closeWithoutCodes();
      }
      return;
    }
    const { account } = event;
    // The codes of a new account can still be on their way, and they show first.
    const isOver = account.state !== 'signedOut' && coming !== 'withAccount';
    change({ account, problem: null, ...(isOver ? { isSigning: false } : {}) });
  };

  /** If it fails, it throws why, for the form to say it. */
  const sign = async <Answer>(ask: () => Promise<Answer>) => {
    change({ isSigning: true });
    try {
      return await ask();
    } catch (thrown) {
      change({ isSigning: false });
      throw thrown;
    }
  };

  return {
    getState: () => state,

    subscribe: (listener: () => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    /** Asks for the account, and follows it from then on. */
    open: async () => {
      try {
        const account = await followAccount(hear);
        // An event is newer than this answer, also when it came first.
        change({ account: state.account ?? account, problem: null });
      } catch (thrown) {
        change({ problem: problemFrom(thrown) });
      }
    },

    // The password goes through here to Rust, and is never put in the state.

    signIn: (email: string, password: string) => sign(() => signIn(email, password)),

    signUp: (email: string, password: string) =>
      makeCodes('withAccount', () => sign(() => signUp(email, password))),

    newCodes: (password: string) => makeCodes('alone', () => newCodes(password)),

    codesAreSaved: () => {
      forgetCodes();
      codesAreSaved();
    },

    /** The window stays open after all. */
    stay: () => change({ isClosing: false }),

    closeAnyway: () => {
      forgetCodes();
      closeWithoutCodes();
    },

    answerJoining,
    signOut,
    syncNow,
  };
}
