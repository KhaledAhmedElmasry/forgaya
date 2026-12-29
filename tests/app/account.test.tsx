import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vitest';
import type { Account, SyncState } from '@/shared/bridge/account';
import type { Problem } from '@/shared/bridge/library';
import { noticeMark } from '../setup/noticeMark';
import { rustAnswers } from '../setup/rust';
import {
  CODES,
  EMAIL,
  JOINING,
  madeUpAccount,
  now,
  SIGNED_OUT,
  signedIn,
} from '../setup/trackit';
import { openApp } from './openApp';

const PASSWORD = 'made-up-password-1';

afterEach(() => {
  vi.useRealTimers();
  vi.restoreAllMocks();
});

/** Opens Settings, with an account and a TMDB key. */
function openSettings(
  first: Account = SIGNED_OUT,
  answers: Parameters<typeof rustAnswers>[0] = {},
) {
  const rust = madeUpAccount(first);
  const asked = rustAnswers({
    has_tmdb_key: () => true,
    ...answers,
    follow_account: rust.follow_account,
  });
  // Before the app opens, because this takes hold of the clipboard too.
  const user = userEvent.setup();
  openApp('#/settings');
  const count = (command: string) =>
    asked.filter((one) => one.command === command).length;
  return { rust, asked, user, count };
}

const region = () => screen.findByRole('region', { name: 'TrackIt account' });
const section = async () => within(await region());
const button = (name: string) => screen.findByRole('button', { name });
const hasFocusInside = async () => (await region()).contains(document.activeElement);

async function fillIn(user: ReturnType<typeof userEvent.setup>) {
  const form = await section();
  await user.type(await form.findByLabelText('Email'), EMAIL);
  await user.type(form.getByLabelText('Password'), PASSWORD);
}

test('the section is between the key and About', async () => {
  openSettings();
  await region();

  const titles = screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent);

  expect(titles).toEqual([
    'Your folders',
    'Names and posters',
    'TrackIt account',
    'About',
  ]);
});

test('without an account it says what one does, and that nobody needs one', async () => {
  openSettings();
  const account = await section();

  expect(await account.findByText(/^You do not need an account/)).toBeVisible();
  expect(account.getByLabelText('Email')).toHaveAttribute('autocomplete', 'username');
  const password = account.getByLabelText('Password');
  expect(password).toHaveAttribute('type', 'password');
  expect(password).toHaveAttribute('autocomplete', 'current-password');
  expect(account.queryByText(/ended your sign-in/)).not.toBeInTheDocument();
  // Nothing was pressed, so nothing takes the keyboard.
  expect(document.body).toHaveFocus();
});

test('signing in sends the form once, and then the account shows', async () => {
  const { rust, asked, user, count } = openSettings(SIGNED_OUT, {
    sign_in: () => undefined,
  });
  await fillIn(user);

  await user.keyboard('{Enter}');
  const waiting = await button('Signing in…');
  await user.click(waiting);
  await user.click(await button('Create an account'));

  expect(count('sign_in')).toBe(1);
  expect(asked).toContainEqual({
    command: 'sign_in',
    args: { email: EMAIL, password: PASSWORD },
  });
  expect(
    screen.queryByRole('button', { name: 'Create account' }),
  ).not.toBeInTheDocument();
  await rust.becomes(signedIn());
  const account = await section();
  expect(account.getByText(EMAIL)).toBeVisible();
  expect(account.getByText('Last synced just now.')).toBeVisible();
  expect(account.queryByLabelText('Password')).not.toBeInTheDocument();
  expect(document.body.innerHTML).not.toContain(PASSWORD);
  expect(await hasFocusInside()).toBe(true);
});

const REFUSALS: [Problem, string][] = [
  [{ kind: 'wrongPassword' }, 'The email or the password is not right.'],
  [
    { kind: 'accountRefused', details: 'Enter a valid email address.' },
    'TrackIt did not accept this. It says: “Enter a valid email address.”',
  ],
  [
    { kind: 'accountRefused', details: '' },
    'TrackIt did not accept this. Check the email and the password.',
  ],
  [
    { kind: 'tooManyTries' },
    'There were too many tries. Wait a few minutes, then try again.',
  ],
  [{ kind: 'trackitUnreachable' }, 'TrackIt can not be reached. Check your internet.'],
  [{ kind: 'trackitNotReady' }, 'TrackIt is not ready for Forgaya yet.'],
  [
    { kind: 'trackitStrange', details: 'no cookie' },
    'TrackIt gave an answer that Forgaya does not understand: no cookie.',
  ],
];

test.each(REFUSALS)('a sign-in that fails says why: %o', async (problem, words) => {
  const { user } = openSettings(SIGNED_OUT, {
    sign_in: () => {
      throw problem;
    },
  });
  await fillIn(user);

  await user.click(await button('Sign in'));

  const account = await section();
  expect(await account.findByRole('alert')).toHaveTextContent(words);
  // Nothing has to be typed again, and the keyboard did not move.
  expect(account.getByLabelText('Email')).toHaveValue(EMAIL);
  expect(account.getByLabelText('Password')).toHaveValue(PASSWORD);
  expect(await button('Sign in')).toHaveFocus();
});

test('the same form makes a new account, and says what a password needs', async () => {
  const { user, asked } = openSettings(SIGNED_OUT, {
    sign_up: () => {
      throw { kind: 'emailTaken' };
    },
  });
  await fillIn(user);

  await user.click(await button('Create an account'));

  const account = await section();
  const password = account.getByLabelText('Password');
  expect(password).toHaveAttribute('autocomplete', 'new-password');
  expect(password).toHaveAccessibleDescription(
    'Use 8 or more letters and numbers, with at least one of each.',
  );
  // Nobody has forgotten the password of an account that is not there yet.
  expect(account.queryByRole('button', { name: /Forgot/ })).not.toBeInTheDocument();
  expect(account.getByLabelText('Email')).toHaveFocus();
  expect(account.getByLabelText('Email')).toHaveValue(EMAIL);

  await user.click(await button('Create account'));
  expect(await account.findByRole('alert')).toHaveTextContent(
    'This email has an account already. Sign in, or use another email.',
  );
  expect(asked.at(-1)).toEqual({
    command: 'sign_up',
    args: { email: EMAIL, password: PASSWORD },
  });

  await user.click(await button('I have an account'));
  expect(account.queryByRole('alert')).not.toBeInTheDocument();
  expect(await button('Sign in')).toBeVisible();
});

test('a forgotten password is changed in the browser', async () => {
  let opens = true;
  const { user, asked } = openSettings(SIGNED_OUT, { open_trackit_page: () => opens });

  await user.click(await button('Forgot your password?'));
  expect(asked.at(-1)).toEqual({
    command: 'open_trackit_page',
    args: { page: 'forgotPassword' },
  });
  expect(screen.queryByText(/^Your browser did not open/)).not.toBeInTheDocument();

  opens = false;
  await user.click(await button('Forgot your password?'));
  expect(await screen.findByText(/track-itt\.vercel\.app$/)).toBeVisible();
});

test('a sign-in that TrackIt ended asks to sign in again', async () => {
  const { rust } = openSettings(signedIn());
  await (await section()).findByText(EMAIL);

  await rust.becomes({ state: 'signedOut', hasEnded: true });

  const account = await section();
  expect(account.getByText(/^TrackIt ended your sign-in/)).toBeVisible();
  expect(account.getByLabelText('Email')).toBeVisible();
});

test('the codes of a new account stay on every page until they are saved', async () => {
  const { rust, user } = openSettings(SIGNED_OUT, { sign_up: () => CODES });
  await user.click(await button('Create an account'));
  await fillIn(user);
  await user.click(await button('Create account'));
  await rust.becomes(signedIn(undefined, false));

  const shown = async () =>
    within(await screen.findByRole('list', { name: 'Your recovery codes' }))
      .getAllByRole('listitem')
      .map((item) => item.textContent);
  expect(await shown()).toEqual(CODES);
  expect(await hasFocusInside()).toBe(true);
  expect(screen.getByText(/^If you forget your password/)).toBeVisible();
  expect(screen.getByText(new RegExp(`${EMAIL}.*7 days`))).toBeVisible();

  await user.click(screen.getByRole('link', { name: 'Home' }));
  expect(await screen.findByText('Your library is empty')).toBeVisible();
  await user.click(screen.getByRole('link', { name: 'Settings' }));
  expect(await shown()).toEqual(CODES);

  await user.click(await button('I saved them'));
  const account = await section();
  expect(account.queryByRole('list')).not.toBeInTheDocument();
  expect(account.getByText('Last synced just now.')).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
  expect(document.body.innerHTML).not.toContain(CODES[0]);
});

test('the codes of an account that could not be signed in show too', async () => {
  const { user } = openSettings(SIGNED_OUT, { sign_up: () => CODES });
  await user.click(await button('Create an account'));
  await fillIn(user);
  await user.click(await button('Create account'));
  expect(await screen.findByText(CODES[0] as string)).toBeVisible();

  await user.click(await button('I saved them'));

  const account = await section();
  expect(await account.findByLabelText('Email')).toBeVisible();
  expect(await button('Sign in')).toBeVisible();
});

async function openCodes(answers: Parameters<typeof rustAnswers>[0] = {}) {
  const opened = openSettings(SIGNED_OUT, { sign_up: () => CODES, ...answers });
  await opened.user.click(await button('Create an account'));
  await fillIn(opened.user);
  await opened.user.click(await button('Create account'));
  await opened.rust.becomes(signedIn(undefined, false));
  return opened;
}

test('the codes can be copied, one on each line', async () => {
  const { user } = await openCodes();

  await user.click(await button('Copy the codes'));

  expect(await screen.findByRole('status')).toHaveTextContent('The codes are copied.');
  expect(await navigator.clipboard.readText()).toBe(CODES.join('\n'));
});

test('codes that can not be copied are selected for the viewer to do it', async () => {
  const { user } = await openCodes();
  vi.spyOn(navigator.clipboard, 'writeText').mockRejectedValue(new Error('refused'));

  await user.click(await button('Copy the codes'));

  expect(await screen.findByRole('status')).toHaveTextContent(
    'The codes are selected. Press Ctrl and C to copy them.',
  );
  const selected = window.getSelection()?.toString();
  expect(CODES.every((code) => selected?.includes(code))).toBe(true);
});

test.each([
  ['Add what I watched on this PC', true],
  ['Only from now on', false],
])('with another account it asks first: %s', async (answer, add) => {
  const { rust, asked, user } = openSettings(JOINING, {
    answer_joining: () => undefined,
  });
  const account = await section();
  expect(await account.findByText(/other@example\.com/)).toBeVisible();
  expect(
    account.getAllByText(new RegExp(EMAIL.replace('.', '\\.'))).length,
  ).toBeGreaterThan(0);
  expect(await button(answer)).toHaveAccessibleDescription(/./);

  await user.click(await button(answer));

  expect(asked.at(-1)).toEqual({ command: 'answer_joining', args: { add } });
  await rust.becomes(signedIn({ state: 'running' }));
  expect((await section()).getByText('Syncing…')).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
});

test('who signed in with the wrong account can leave it before anything is added', async () => {
  const { asked, user } = openSettings(JOINING, { sign_out: () => undefined });

  await user.click(await button('Sign out'));

  expect(asked.at(-1)?.command).toBe('sign_out');
});

test('an answer that can not be saved says why, and can be given again', async () => {
  const { user, count } = openSettings(JOINING, {
    answer_joining: () => {
      throw { kind: 'savedDataUnusable', details: 'locked' };
    },
  });

  await user.click(await button('Only from now on'));
  expect(await (await section()).findByRole('alert')).toHaveTextContent(/locked/);
  await user.click(await button('Only from now on'));

  expect(count('answer_joining')).toBe(2);
});

const AGO: [number, string][] = [
  [59, 'Last synced just now.'],
  [60, 'Last synced 1 minute ago.'],
  [5 * 60 + 10, 'Last synced 5 minutes ago.'],
  [60 * 60, 'Last synced 1 hour ago.'],
  [23 * 60 * 60, 'Last synced 23 hours ago.'],
  [24 * 60 * 60, 'Last synced 1 day ago.'],
  [9 * 24 * 60 * 60, 'Last synced 9 days ago.'],
  // The clock of the computer was set back.
  [-500, 'Last synced just now.'],
];

test.each(AGO)('a sync %i seconds ago', async (seconds, words) => {
  openSettings(signedIn({ state: 'done', at: now() - seconds }));

  expect(await (await section()).findByText(words)).toBeVisible();
});

test('the time since the last sync goes on by itself', async () => {
  vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] });
  openSettings(signedIn());
  expect(await screen.findByText('Last synced just now.')).toBeVisible();

  await act(async () => vi.advanceTimersByTime(3 * 60_000 + 1000));

  expect(screen.getByText('Last synced 3 minutes ago.')).toBeVisible();
});

test('a failed sync says why, that it is tried again, and when it last worked', async () => {
  const at = now() - 2 * 60 * 60;
  const failed: SyncState = {
    state: 'failed',
    problem: { kind: 'trackitUnreachable' },
    at,
  };
  const { rust } = openSettings(signedIn(failed));
  const account = await section();

  expect(await account.findByText(/^TrackIt can not be reached/)).toHaveTextContent(
    'Forgaya tries again by itself.',
  );
  expect(noticeMark(account.getByText(/^TrackIt can not be reached/))).toBe('danger');
  expect(account.getByText('Last synced 2 hours ago.')).toBeVisible();

  await rust.becomes(signedIn({ ...failed, at: null }));
  expect(account.getByText('Not synced yet.')).toBeVisible();
});

test('Sync now runs once at a time, and a reader hears what came of it', async () => {
  const { rust, user, count } = openSettings(signedIn(), { sync_now: () => undefined });
  const press = await button('Sync now');
  // What syncs by itself is not read out.
  expect((await section()).queryByRole('status')).not.toBeInTheDocument();

  await user.click(press);
  await rust.becomes(signedIn({ state: 'running' }));
  expect((await section()).getByRole('status')).toHaveTextContent('Syncing…');
  await user.click(press);

  expect(count('sync_now')).toBe(1);
  expect(press).toHaveFocus();
  await rust.becomes(signedIn());
  expect((await section()).getByRole('status')).toHaveTextContent(
    'Last synced just now.',
  );
});

test('TrackIt opens in the browser, or its address shows', async () => {
  const { asked, user } = openSettings(signedIn(), { open_trackit_page: () => false });

  await user.click(await button('Open TrackIt'));

  expect(asked.at(-1)).toEqual({ command: 'open_trackit_page', args: { page: 'home' } });
  expect(await screen.findByText(/track-itt\.vercel\.app$/)).toBeVisible();
});

test('signing out asks first, and says that nothing is lost', async () => {
  const { rust, user, count } = openSettings(signedIn(), { sign_out: () => undefined });

  await user.click(await button('Sign out'));
  const account = await section();
  expect(account.getByText(/stays on this computer and in TrackIt/)).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
  await user.click(await button('Stay signed in'));
  expect(count('sign_out')).toBe(0);

  await user.click(await button('Sign out'));
  await user.click(await button('Sign out'));
  expect(count('sign_out')).toBe(1);
  await rust.becomes(SIGNED_OUT);
  expect(await account.findByLabelText('Email')).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
});

test('the reminder to confirm the email shows until it is done', async () => {
  const { rust } = openSettings(signedIn(undefined, false));
  const account = await section();
  expect(await account.findByText(/7 days/)).toBeVisible();
  expect(noticeMark(account.getByText(/7 days/))).toBe('warning');

  await rust.becomes(signedIn(undefined, true));

  expect(account.queryByText(/7 days/)).not.toBeInTheDocument();
});

test('without a TMDB key it says that titles need their names to sync', async () => {
  openSettings(signedIn(), { has_tmdb_key: () => false });

  expect(
    await (await section()).findByText(/^Titles need their TMDB names/),
  ).toBeVisible();
});

test('with a key there is no such line', async () => {
  openSettings(signedIn());
  await (await section()).findByText(EMAIL);

  expect(screen.queryByText(/^Titles need their TMDB names/)).not.toBeInTheDocument();
});

test('an account that can not be asked for says why, and can be asked for again', async () => {
  let isLocked = true;
  rustAnswers({
    follow_account: () => {
      if (isLocked) {
        throw { kind: 'keyStoreUnusable', details: 'locked' };
      }
      return SIGNED_OUT;
    },
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const account = await section();
  expect(await account.findByText(/password store of Windows: locked/)).toBeVisible();

  isLocked = false;
  await user.click(account.getByRole('button', { name: 'Try again' }));

  expect(await account.findByLabelText('Email')).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
});

test('what happens to the account does not take the keyboard from elsewhere', async () => {
  const { rust } = openSettings(signedIn());
  await (await section()).findByText(EMAIL);
  const home = screen.getByRole('link', { name: 'Home' });
  act(() => home.focus());

  await rust.becomes({ state: 'signedOut', hasEnded: true });
  await waitFor(async () =>
    expect((await section()).getByLabelText('Email')).toBeVisible(),
  );

  expect(home).toHaveFocus();
});

test('new codes ask for the password, and say that the old ones stop working', async () => {
  const { asked, user, count } = openSettings(signedIn(), { new_codes: () => CODES });
  const account = await section();

  await user.click(await button('Generate new codes'));
  const warning = account.getByText(/the old ones stop working/);
  expect(noticeMark(warning)).toBe('warning');
  expect(await hasFocusInside()).toBe(true);
  await user.click(await button('Cancel'));
  expect(count('new_codes')).toBe(0);
  expect(await button('Sync now')).toBeVisible();

  await user.click(await button('Generate new codes'));
  const box = account.getByLabelText('Your TrackIt password');
  expect(box).toHaveAttribute('type', 'password');
  await user.type(box, PASSWORD);
  await user.click(await button('Generate them'));

  expect(asked).toContainEqual({ command: 'new_codes', args: { password: PASSWORD } });
  expect(await screen.findByText(CODES[0] as string)).toBeVisible();
  // This email was confirmed long ago.
  expect(screen.queryByText(/7 days/)).not.toBeInTheDocument();
  await user.click(await button('I saved them'));
  expect(await button('Generate new codes')).toBeVisible();
  expect(document.body.innerHTML).not.toContain(CODES[0]);
});

test.each<[Problem, RegExp]>([
  [{ kind: 'notYourPassword' }, /^This is not your TrackIt password/],
  [{ kind: 'noNewCodesYet' }, /Your old codes still work\.$/],
  [{ kind: 'newCodesUnsure' }, /your old codes may have stopped working/],
])(
  'without new codes it says what that means for the old ones: %o',
  async (problem, words) => {
    const { user } = openSettings(signedIn(), {
      new_codes: () => {
        throw problem;
      },
    });
    await user.click(await button('Generate new codes'));

    await user.type(
      await screen.findByLabelText('Your TrackIt password'),
      `${PASSWORD}{Enter}`,
    );

    expect(await screen.findByRole('alert')).toHaveTextContent(words);
    expect(await button('Generate them')).toBeVisible();
  },
);

test('closing the window asks about codes that are not saved, on every page', async () => {
  const { rust, user, count } = await openCodes({ close_without_codes: () => undefined });
  await user.click(screen.getByRole('link', { name: 'Home' }));

  await rust.asksBeforeClosing();
  const question = () =>
    screen.findByRole('dialog', { name: 'Your recovery codes are not saved yet' });
  const shown = within(await question());
  expect(shown.getAllByRole('listitem').map((item) => item.textContent)).toEqual(CODES);
  await user.click(shown.getByRole('button', { name: 'Copy the codes' }));
  expect(await shown.findByText('The codes are copied.')).toBeVisible();
  await user.click(shown.getByRole('button', { name: 'Go back' }));
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  expect(count('close_without_codes')).toBe(0);

  await rust.asksBeforeClosing();
  const close = within(await question()).getByRole('button', { name: 'Close anyway' });
  expect(close).toHaveClass('border-danger');
  await user.click(close);
  expect(count('close_without_codes')).toBe(1);
});

test('closing while the codes are on their way says to wait, and then shows them', async () => {
  let answer = (_: string[]) => {};
  const { rust, user } = openSettings(signedIn(), {
    new_codes: () =>
      new Promise<string[]>((resolve) => {
        answer = resolve;
      }),
  });
  await user.click(await button('Generate new codes'));
  await user.type(
    await screen.findByLabelText('Your TrackIt password'),
    `${PASSWORD}{Enter}`,
  );

  await rust.asksBeforeClosing();
  const question = within(await screen.findByRole('dialog'));
  expect(question.getByText(/^TrackIt is making your recovery codes/)).toBeVisible();
  expect(question.queryByRole('button', { name: 'Copy the codes' })).toBeNull();
  await act(async () => answer(CODES));

  expect(question.getAllByRole('listitem')).toHaveLength(10);
});
