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
  stopSigningIn,
  syncNow,
} from '@/shared/bridge/account';
import { type Problem, problemFrom } from '@/shared/bridge/library';
import type { LibraryStore } from '@/shared/library/libraryStore';
import { createNewsStore } from '@/shared/news/newsStore';
import type { UpdatesStore } from '@/shared/updates/updatesStore';

export type AccountState = {
  /** `undefined` until Rust answers. */
  account: Account | undefined;
  /** Why Rust could not say which account there is. */
  problem: Problem | null;
  /** The browser is open for the viewer, and Forgaya waits for what comes of it. */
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

/**
 * The account on TrackIt, for all the pages. The library and the news follow what it brings.
 * Rust also tells here that the window shows again, which matters to the others.
 */
export function createAccountStore(
  library: LibraryStore,
  updates: UpdatesStore,
  news = createNewsStore(),
) {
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

  /** Codes are on their way. */
  let areCodesComing = false;

  /** Has codes made, and keeps them until the viewer has saved them. */
  const makeCodes = async (password: string) => {
    areCodesComing = true;
    try {
      const codes = await newCodes(password);
      window.addEventListener('beforeunload', askBeforeLeaving);
      change({ codes });
    } catch (thrown) {
      change({ isClosing: false });
      throw thrown;
    } finally {
      areCodesComing = false;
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
      if (state.codes !== null || areCodesComing) {
        change({ isClosing: true });
      } else {
        closeWithoutCodes();
      }
      return;
    }
    if (event.kind === 'news') {
      news.hear(event.news);
      return;
    }
    if (event.kind === 'openNotices') {
      news.wasOpened();
      return;
    }
    if (event.kind === 'openedAgain') {
      library.lookAgain();
      updates.open();
      return;
    }
    const { account } = event;
    const isIn = account.state !== 'signedOut';
    change({ account, problem: null, ...(isIn ? { isSigning: false } : {}) });
  };

  /** If it fails, it throws why, for the page to say it. */
  const sign = async () => {
    change({ isSigning: true });
    let isIn = false;
    try {
      isIn = await signIn();
    } finally {
      // Otherwise it is over when the event with the account is here.
      if (!isIn) {
        change({ isSigning: false });
      }
    }
  };

  return {
    news,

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
        news.open();
      } catch (thrown) {
        change({ problem: problemFrom(thrown) });
      }
    },

    signIn: sign,
    stopSigningIn,

    // The password goes through here to Rust, and is never put in the state.
    newCodes: makeCodes,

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
