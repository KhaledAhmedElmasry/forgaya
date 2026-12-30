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

const region = () => screen.findByRole('region', { name: 'Trackema account' });
const section = async () => within(await region());
const button = (name: string) => screen.findByRole('button', { name });
const hasFocusInside = async () => (await region()).contains(document.activeElement);

test('the section is between the key and About', async () => {
  openSettings();
  await region();

  const titles = screen.getAllByRole('heading', { level: 2 }).map((h) => h.textContent);

  expect(titles).toEqual([
    'Your folders',
    'Names and posters',
    'Trackema account',
    'About',
  ]);
});

test('without an account it says what one does, and has one button for it', async () => {
  openSettings();
  const account = await section();

  expect(
    await account.findByText('Use the same list here and on Trackema'),
  ).toBeVisible();
  expect(account.getByText(/Without an account, everything stays/)).toBeVisible();
  expect(account.getByText(/^Opens Trackema in your browser/)).toBeVisible();
  expect(account.getAllByRole('button').map((one) => one.textContent)).toEqual([
    'Log in with Trackema',
  ]);
  // Nobody types a password here.
  expect(account.queryByRole('textbox')).not.toBeInTheDocument();
  expect(account.queryByText(/ended your login/)).not.toBeInTheDocument();
  // Nothing was pressed, so nothing takes the keyboard.
  expect(document.body).toHaveFocus();
});

/** What Rust answers once the viewer is back from the browser. */
function browser() {
  let answer = (_: boolean) => {};
  const sign_in = () =>
    new Promise<boolean>((resolve) => {
      answer = resolve;
    });
  return {
    sign_in,
    comesBack: (isSignedIn: boolean) => act(async () => answer(isSignedIn)),
  };
}

test('logging in waits for the browser once, and then the account shows', async () => {
  const { sign_in, comesBack } = browser();
  const { rust, user, count } = openSettings(SIGNED_OUT, { sign_in });

  await user.click(await button('Log in with Trackema'));
  const waiting = await button('Waiting for your browser…');
  await user.click(waiting);

  expect(count('sign_in')).toBe(1);
  expect(waiting).toHaveFocus();
  expect(screen.getByRole('status')).toHaveTextContent(/^Finish in your browser/);
  await rust.becomes(signedIn());
  await comesBack(true);
  const account = await section();
  expect(account.getByText(EMAIL)).toBeVisible();
  expect(
    account.getByText('Everything is the same on both. Last checked just now.'),
  ).toBeVisible();
  expect(account.queryByRole('button', { name: /^Log in/ })).not.toBeInTheDocument();
  expect(await hasFocusInside()).toBe(true);
});

test('who changes their mind can stop waiting, and begin again', async () => {
  const { sign_in, comesBack } = browser();
  const { user, count } = openSettings(SIGNED_OUT, {
    sign_in,
    stop_signing_in: () => undefined,
  });
  await user.click(await button('Log in with Trackema'));

  await user.click(await button('Cancel'));
  expect(count('stop_signing_in')).toBe(1);
  await comesBack(false);

  expect(await button('Log in with Trackema')).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Cancel' })).not.toBeInTheDocument();
  expect((await section()).queryByRole('alert')).not.toBeInTheDocument();
  expect(await hasFocusInside()).toBe(true);
  await user.click(await button('Log in with Trackema'));
  expect(count('sign_in')).toBe(2);
});

const REFUSALS: [Problem, string][] = [
  [
    { kind: 'browserUnusable' },
    'Your browser did not open. Check which one is the default in Windows, then try again.',
  ],
  [
    { kind: 'signInTooLate' },
    'This login took too long, or was used already. Log in again.',
  ],
  [
    { kind: 'accountRefused', details: 'Something is missing.' },
    'Trackema did not accept this. It says: “Something is missing.”',
  ],
  [{ kind: 'accountRefused', details: '' }, 'Trackema did not accept this. Try again.'],
  [
    { kind: 'tooManyTries' },
    'There were too many tries. Wait a few minutes, then try again.',
  ],
  [{ kind: 'trackitUnreachable' }, 'Trackema can not be reached. Check your internet.'],
  [{ kind: 'trackitNotReady' }, 'Trackema is not ready for Forgaya yet.'],
  [
    { kind: 'trackitStrange', details: 'no cookie' },
    'Trackema gave an answer that Forgaya does not understand: no cookie.',
  ],
];

test.each(REFUSALS)('a login that fails says why: %o', async (problem, words) => {
  const { user } = openSettings(SIGNED_OUT, {
    sign_in: () => {
      throw problem;
    },
  });

  await user.click(await button('Log in with Trackema'));

  expect(await (await section()).findByRole('alert')).toHaveTextContent(words);
  expect(await button('Log in with Trackema')).toHaveFocus();
});

test('a login that Trackema ended asks to log in again', async () => {
  const { rust } = openSettings(signedIn());
  await (await section()).findByText(EMAIL);

  await rust.becomes({ state: 'signedOut', hasEnded: true });

  expect((await section()).getByText(/^Trackema ended your login/)).toBeVisible();
  expect(await button('Log in with Trackema')).toBeVisible();
});

test('the codes stay on every page until they are saved', async () => {
  const { user } = await openCodes();

  const shown = async () =>
    within(await screen.findByRole('list', { name: 'Your recovery codes' }))
      .getAllByRole('listitem')
      .map((item) => item.textContent);
  expect(await shown()).toEqual(CODES);
  expect(await hasFocusInside()).toBe(true);
  expect(screen.getByText(/^If you forget your password/)).toBeVisible();

  await user.click(screen.getByRole('link', { name: 'Home' }));
  expect(await screen.findByText('Your library is empty')).toBeVisible();
  await user.click(screen.getByRole('link', { name: 'Settings' }));
  expect(await shown()).toEqual(CODES);

  await user.click(await button('I saved them'));
  const account = await section();
  expect(account.queryByRole('list')).not.toBeInTheDocument();
  expect(account.getByText(/Last checked just now\.$/)).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
  expect(document.body.innerHTML).not.toContain(CODES[0]);
});

async function openCodes(answers: Parameters<typeof rustAnswers>[0] = {}) {
  const opened = openSettings(signedIn(), { new_codes: () => CODES, ...answers });
  await opened.user.click(await button('Generate new codes'));
  await opened.user.type(
    await screen.findByLabelText('Your Trackema password'),
    `${PASSWORD}{Enter}`,
  );
  await screen.findByRole('list', { name: 'Your recovery codes' });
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
  expect((await section()).getByText('Checking…')).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
});

test('who signed in with the wrong account can leave it before anything is added', async () => {
  const { asked, user } = openSettings(JOINING, { sign_out: () => undefined });

  await user.click(await button('Log out'));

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
  [59, 'Everything is the same on both. Last checked just now.'],
  [60, 'Everything is the same on both. Last checked 1 minute ago.'],
  [5 * 60 + 10, 'Everything is the same on both. Last checked 5 minutes ago.'],
  [60 * 60, 'Everything is the same on both. Last checked 1 hour ago.'],
  [23 * 60 * 60, 'Everything is the same on both. Last checked 23 hours ago.'],
  [24 * 60 * 60, 'Everything is the same on both. Last checked 1 day ago.'],
  [9 * 24 * 60 * 60, 'Everything is the same on both. Last checked 9 days ago.'],
  // The clock of the computer was set back.
  [-500, 'Everything is the same on both. Last checked just now.'],
];

test.each(AGO)('a sync %i seconds ago', async (seconds, words) => {
  openSettings(signedIn({ state: 'done', at: now() - seconds }));

  expect(await (await section()).findByText(words)).toBeVisible();
});

test('the time since the last sync goes on by itself', async () => {
  vi.useFakeTimers({ toFake: ['Date', 'setInterval', 'clearInterval'] });
  openSettings(signedIn());
  expect(
    await screen.findByText('Everything is the same on both. Last checked just now.'),
  ).toBeVisible();

  await act(async () => vi.advanceTimersByTime(3 * 60_000 + 1000));

  expect(
    screen.getByText('Everything is the same on both. Last checked 3 minutes ago.'),
  ).toBeVisible();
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

  expect(await account.findByText(/^Trackema can not be reached/)).toHaveTextContent(
    'Forgaya tries again by itself.',
  );
  expect(noticeMark(account.getByText(/^Trackema can not be reached/))).toBe('danger');
  expect(account.getByText('Last checked 2 hours ago.')).toBeVisible();

  await rust.becomes(signedIn({ ...failed, at: null }));
  expect(account.getByText('Not checked yet.')).toBeVisible();
});

test('Check now runs once at a time, and a reader hears what came of it', async () => {
  const { rust, user, count } = openSettings(signedIn(), { sync_now: () => undefined });
  const press = await button('Check now');
  // What syncs by itself is not read out.
  expect((await section()).queryByRole('status')).not.toBeInTheDocument();

  await user.click(press);
  await rust.becomes(signedIn({ state: 'running' }));
  expect((await section()).getByRole('status')).toHaveTextContent('Checking…');
  await user.click(press);

  expect(count('sync_now')).toBe(1);
  expect(press).toHaveFocus();
  await rust.becomes(signedIn());
  expect((await section()).getByRole('status')).toHaveTextContent(
    'Everything is the same on both. Last checked just now.',
  );
});

test('Trackema opens in the browser, or its address shows', async () => {
  const { asked, user } = openSettings(signedIn(), { open_trackit: () => false });

  await user.click(await button('Open Trackema'));

  expect(asked.at(-1)?.command).toBe('open_trackit');
  expect(await screen.findByText(/track-itt\.vercel\.app$/)).toBeVisible();
});

test('logging out asks first, and says that nothing is lost', async () => {
  const { rust, user, count } = openSettings(signedIn(), { sign_out: () => undefined });

  await user.click(await button('Log out'));
  const account = await section();
  expect(account.getByText(/stays on this computer and in Trackema/)).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
  await user.click(await button('Stay logged in'));
  expect(count('sign_out')).toBe(0);

  await user.click(await button('Log out'));
  await user.click(await button('Log out'));
  expect(count('sign_out')).toBe(1);
  await rust.becomes(SIGNED_OUT);
  expect(await button('Log in with Trackema')).toBeVisible();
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

  expect(await button('Log in with Trackema')).toBeVisible();
  expect(await hasFocusInside()).toBe(true);
});

test('what happens to the account does not take the keyboard from elsewhere', async () => {
  const { rust } = openSettings(signedIn());
  await (await section()).findByText(EMAIL);
  const home = screen.getByRole('link', { name: 'Home' });
  act(() => home.focus());

  await rust.becomes({ state: 'signedOut', hasEnded: true });
  expect(await button('Log in with Trackema')).toBeVisible();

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
  expect(await button('Check now')).toBeVisible();

  await user.click(await button('Generate new codes'));
  const box = account.getByLabelText('Your Trackema password');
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
  [{ kind: 'notYourPassword' }, /^This is not your Trackema password/],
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
      await screen.findByLabelText('Your Trackema password'),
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
    await screen.findByLabelText('Your Trackema password'),
    `${PASSWORD}{Enter}`,
  );

  await rust.asksBeforeClosing();
  const question = within(await screen.findByRole('dialog'));
  expect(question.getByText(/^Trackema is making your recovery codes/)).toBeVisible();
  expect(question.queryByRole('button', { name: 'Copy the codes' })).toBeNull();
  await act(async () => answer(CODES));

  expect(question.getAllByRole('listitem')).toHaveLength(10);
});
