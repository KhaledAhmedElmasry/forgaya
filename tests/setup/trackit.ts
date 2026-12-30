import type { Channel } from '@tauri-apps/api/core';
import { act } from '@testing-library/react';
import type { Account, AccountEvent, SyncState } from '@/shared/bridge/account';
import type { News } from '@/shared/bridge/news';

/** Only addresses that nobody can have. */
export const EMAIL = 'viewer@example.com';

export const SIGNED_OUT: Account = { state: 'signedOut', hasEnded: false };

export const JOINING: Account = {
  state: 'joining',
  email: EMAIL,
  before: 'other@example.com',
};

export const now = () => Math.floor(Date.now() / 1000);

export function signedIn(sync?: SyncState, isVerified = true): Account {
  return {
    state: 'signedIn',
    email: EMAIL,
    isVerified,
    sync: sync ?? { state: 'done', at: now() },
  };
}

export const CODES = Array.from({ length: 10 }, (_, index) => `MADE-UP${index}-CODE`);

/**
 * Stands where Rust keeps the account. Nothing changes by itself: a test says what Rust
 * tells and when, so it can also come late or in another order.
 */
export function madeUpAccount(first: Account = SIGNED_OUT) {
  let events: Channel<AccountEvent> | undefined;
  const tell = async (event: AccountEvent) => {
    if (events === undefined) {
      throw new Error('Nobody follows the account');
    }
    const { onmessage } = events;
    await act(async () => onmessage(event));
  };

  return {
    follow_account: (args: unknown) => {
      events = (args as { events: Channel<AccountEvent> }).events;
      return first;
    },
    becomes: (account: Account) => tell({ kind: 'account', account }),
    changesLibrary: () => tell({ kind: 'libraryChanged' }),
    tellsNews: (news: News) => tell({ kind: 'news', news }),
    opensNotices: () => tell({ kind: 'openNotices' }),
    opensAgain: () => tell({ kind: 'openedAgain' }),
    asksBeforeClosing: () => tell({ kind: 'askBeforeClosing' }),
  };
}
