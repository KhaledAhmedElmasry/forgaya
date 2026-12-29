import type { Channel } from '@tauri-apps/api/core';
import { beforeEach, expect, test } from 'vitest';
import { createAccountStore } from '@/shared/account/accountStore';
import type { Account, AccountEvent } from '@/shared/bridge/account';
import { createLibraryStore } from '@/shared/library/libraryStore';
import { madeUpLibrary, movie, rustAnswers } from '../setup/rust';
import {
  CODES,
  EMAIL,
  JOINING,
  madeUpAccount,
  SIGNED_OUT,
  signedIn,
} from '../setup/trackit';

const PASSWORD = 'made-up-password-1';

let library: ReturnType<typeof createLibraryStore>;
beforeEach(() => {
  library = createLibraryStore();
});

async function openStore(answers: Parameters<typeof rustAnswers>[0] = {}) {
  const asked = rustAnswers(answers);
  const store = createAccountStore(library);
  await store.open();
  return { asked, store };
}

test('the account is not known until Rust answers', async () => {
  rustAnswers({ follow_account: () => SIGNED_OUT });
  const store = createAccountStore(library);

  expect(store.getState().account).toBeUndefined();
  await store.open();

  expect(store.getState().account).toEqual(SIGNED_OUT);
});

test('what Rust tells later is what counts', async () => {
  const rust = madeUpAccount();
  const { store } = await openStore({ follow_account: rust.follow_account });

  await rust.becomes(JOINING);

  expect(store.getState().account).toEqual(JOINING);
});

test('an event that comes before the first answer is not replaced by it', async () => {
  let answer = (_: Account) => {};
  let events: Channel<AccountEvent> | undefined;
  rustAnswers({
    follow_account: (args) => {
      events = (args as { events: Channel<AccountEvent> }).events;
      return new Promise((resolve) => {
        answer = resolve;
      });
    },
  });
  const store = createAccountStore(library);
  const opening = store.open();

  events?.onmessage({ kind: 'account', account: JOINING });
  answer(SIGNED_OUT);
  await opening;

  expect(store.getState().account).toEqual(JOINING);
});

test('an account that can not be asked for says why, and can be asked for again', async () => {
  let isLocked = true;
  const { store } = await openStore({
    follow_account: () => {
      if (isLocked) {
        throw { kind: 'keyStoreUnusable', details: 'locked' };
      }
      return SIGNED_OUT;
    },
  });
  expect(store.getState()).toMatchObject({
    account: undefined,
    problem: { kind: 'keyStoreUnusable', details: 'locked' },
  });

  isLocked = false;
  await store.open();

  expect(store.getState()).toMatchObject({ account: SIGNED_OUT, problem: null });
});

test('signing in is over when Rust says so, and not a moment before', async () => {
  const rust = madeUpAccount();
  const { store, asked } = await openStore({
    follow_account: rust.follow_account,
    sign_in: () => undefined,
  });

  await store.signIn(EMAIL, PASSWORD);
  expect(asked.at(-1)).toEqual({
    command: 'sign_in',
    args: { email: EMAIL, password: PASSWORD },
  });
  expect(store.getState().isSigning).toBe(true);
  await rust.becomes(signedIn());

  expect(store.getState().isSigning).toBe(false);
});

test('a refused sign-in throws why, and the next try is free', async () => {
  const { store } = await openStore({
    sign_in: () => {
      throw { kind: 'wrongPassword' };
    },
  });

  await expect(store.signIn(EMAIL, PASSWORD)).rejects.toEqual({ kind: 'wrongPassword' });

  expect(store.getState().isSigning).toBe(false);
});

test.each(['before', 'after'])(
  'the codes are kept when the event comes %s them',
  async (order) => {
    const rust = madeUpAccount();
    let giveCodes = (_: string[]) => {};
    const { store } = await openStore({
      follow_account: rust.follow_account,
      sign_up: () =>
        new Promise((resolve) => {
          giveCodes = resolve;
        }),
    });

    const signing = store.signUp(EMAIL, PASSWORD);
    if (order === 'before') {
      await rust.becomes(signedIn(undefined, false));
      // Nothing else may show in the short time until the codes are here.
      expect(store.getState().isSigning).toBe(true);
    }
    giveCodes(CODES);
    await signing;
    if (order === 'after') {
      await rust.becomes(signedIn(undefined, false));
    }

    expect(store.getState()).toMatchObject({ codes: CODES, isSigning: false });
    store.codesAreSaved();
    expect(store.getState().codes).toBeNull();
  },
);

test('the password never gets into the state', async () => {
  const states: string[] = [];
  const rust = madeUpAccount();
  const { store } = await openStore({
    follow_account: rust.follow_account,
    sign_in: () => {
      throw { kind: 'wrongPassword' };
    },
    sign_up: () => CODES,
  });
  store.subscribe(() => states.push(JSON.stringify(store.getState())));

  await store.signIn(EMAIL, PASSWORD).catch(() => {});
  await store.signUp(EMAIL, PASSWORD);

  expect(states.length).toBeGreaterThan(2);
  expect(states.join()).not.toContain(PASSWORD);
});

test('what a sync brings is loaded into the library', async () => {
  const rust = madeUpAccount(signedIn());
  let saved = madeUpLibrary();
  await openStore({ follow_account: rust.follow_account, library: () => saved });
  await library.reload();

  saved = madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] });
  await rust.changesLibrary();

  await expect.poll(() => library.getState().library).toEqual(saved);
});

test('a library that can not be loaded after a sync stays as it is, without a word', async () => {
  const rust = madeUpAccount(signedIn());
  const saved = madeUpLibrary();
  let isBroken = false;
  const { asked } = await openStore({
    follow_account: rust.follow_account,
    library: () => {
      if (isBroken) {
        throw { kind: 'savedDataUnusable', details: 'locked' };
      }
      return saved;
    },
  });
  await library.reload();
  const before = library.getState();

  isBroken = true;
  await rust.changesLibrary();

  expect(asked.filter(({ command }) => command === 'library')).toHaveLength(2);
  expect(library.getState()).toEqual(before);
});

test('F5 asks before it takes away codes that are not saved', async () => {
  const { store } = await openStore({
    follow_account: () => SIGNED_OUT,
    sign_up: () => CODES,
    codes_are_saved: () => undefined,
  });
  const leaves = () =>
    window.dispatchEvent(new Event('beforeunload', { cancelable: true }));

  await store.signUp(EMAIL, PASSWORD);
  expect(leaves()).toBe(false);

  store.codesAreSaved();
  expect(leaves()).toBe(true);
});

test('new codes wait for the viewer as the first ones do', async () => {
  const { asked, store } = await openStore({
    follow_account: () => signedIn(),
    new_codes: () => CODES,
    codes_are_saved: () => undefined,
  });

  await store.newCodes(PASSWORD);

  expect(asked.at(-1)).toEqual({ command: 'new_codes', args: { password: PASSWORD } });
  expect(store.getState().codes).toEqual(CODES);
  expect(JSON.stringify(store.getState())).not.toContain(PASSWORD);
  store.codesAreSaved();
  expect(store.getState().codes).toBeNull();
  expect(asked.at(-1)?.command).toBe('codes_are_saved');
});

test('closing is a question only while there are codes, or while they come', async () => {
  const rust = madeUpAccount(signedIn());
  let answer = (_: string[]) => {};
  let refuse = (_: unknown) => {};
  const { asked, store } = await openStore({
    follow_account: rust.follow_account,
    new_codes: () =>
      new Promise<string[]>((resolve, reject) => {
        answer = resolve;
        refuse = reject;
      }),
    codes_are_saved: () => undefined,
    close_without_codes: () => undefined,
  });
  const closes = () =>
    asked.filter(({ command }) => command === 'close_without_codes').length;

  // Nothing would be lost, so nobody is asked.
  await rust.asksBeforeClosing();
  expect(store.getState().isClosing).toBe(false);
  expect(closes()).toBe(1);

  const first = store.newCodes(PASSWORD).catch(() => {});
  await rust.asksBeforeClosing();
  expect(store.getState().isClosing).toBe(true);
  refuse({ kind: 'trackitUnreachable' });
  await first;
  expect(store.getState().isClosing).toBe(false);

  const second = store.newCodes(PASSWORD);
  await rust.asksBeforeClosing();
  answer(CODES);
  await second;
  expect(store.getState().isClosing).toBe(true);
  store.stay();
  expect(store.getState()).toMatchObject({ isClosing: false, codes: CODES });
  expect(closes()).toBe(1);
});
