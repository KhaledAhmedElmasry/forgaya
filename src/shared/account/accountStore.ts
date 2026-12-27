import {
  type Account,
  type AccountEvent,
  answerJoining,
  followAccount,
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
   * The recovery codes of a new account, until the viewer has saved them. They come only
   * once, so they have to stay when another page opens.
   */
  codes: string[] | null;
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
  };
  const listeners = new Set<() => void>();

  const change = (changes: Partial<AccountState>) => {
    state = { ...state, ...changes };
    for (const listener of listeners) {
      listener();
    }
  };

  let isSigningUp = false;

  const hear = (event: AccountEvent) => {
    if (event.kind === 'libraryChanged') {
      // Nobody asked for this, so nobody is told that it failed. What shows is still right.
      library.reload().catch(() => {});
      return;
    }
    const { account } = event;
    // The codes of a new account can still be on their way, and they show first.
    const isOver = account.state !== 'signedOut' && !isSigningUp;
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

    signUp: async (email: string, password: string) => {
      isSigningUp = true;
      try {
        const codes = await sign(() => signUp(email, password));
        window.addEventListener('beforeunload', askBeforeLeaving);
        change({ codes, isSigning: false });
      } finally {
        isSigningUp = false;
      }
    },

    codesAreSaved: () => {
      window.removeEventListener('beforeunload', askBeforeLeaving);
      change({ codes: null });
    },

    answerJoining,
    signOut,
    syncNow,
  };
}
