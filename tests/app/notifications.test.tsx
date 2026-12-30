import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { afterEach, expect, test, vi } from 'vitest';
import type { Account } from '@/shared/bridge/account';
import type { News, NewsNotice } from '@/shared/bridge/news';
import { madeUpLibrary, NOTHING_NEW, rustAnswers, series } from '../setup/rust';
import { madeUpAccount, SIGNED_OUT, signedIn } from '../setup/trackit';
import { openApp } from './openApp';

const LIGHTS = 202;
const TIDE = 204;

afterEach(() => vi.useRealTimers());

function notice(id: string, about: Partial<NewsNotice> = {}): NewsNotice {
  return {
    id,
    series: LIGHTS,
    title: 'New Episode: Northern Lights',
    words: 'In the words of the website.',
    season: 3,
    episode: 6,
    episodeName: 'The Quiet Hour',
    isRead: false,
    madeAt: Date.now() - 20 * 60_000,
    ...about,
  };
}

const NEWS: News = {
  canNotify: true,
  unread: 2,
  notices: [
    notice('a'),
    notice('b', { series: 999, title: 'New Episode: Paper Strings', episode: 1 }),
    notice('c', { isRead: true, season: null, episode: null }),
  ],
  switches: [
    { series: TIDE, isOn: false, name: 'Tide Pool' },
    { series: LIGHTS, isOn: true, name: null },
    { series: 5, isOn: true, name: null },
  ],
  isOnDesktop: true,
};

type Place = {
  address?: string;
  account?: Account;
  answers?: Parameters<typeof rustAnswers>[0];
};

/** Opens the app with an account, and one of its series on this computer. */
function open(
  news: News = NEWS,
  { address = '#/notifications', account = signedIn(), answers = {} }: Place = {},
) {
  const rust = madeUpAccount(account);
  const lights = series('Northern Lights', 2015, [], { tmdbId: LIGHTS });
  const asked = rustAnswers({
    library: () => madeUpLibrary({ series: [lights] }),
    has_tmdb_key: () => true,
    check_library: () => NOTHING_NEW,
    follow_account: rust.follow_account,
    news: () => news,
    mark_read: () => undefined,
    delete_notices: () => undefined,
    switch_series: () => undefined,
    show_on_desktop: () => undefined,
    ...answers,
  });
  const user = userEvent.setup();
  openApp(address);
  return { rust, asked, user };
}

const rows = async () =>
  within(await screen.findByRole('list', { name: 'New episodes' })).getAllByRole(
    'listitem',
  );
const row = async (index: number) => (await rows())[index] as HTMLElement;
const count = () => screen.queryByText(/^\d+ new$/)?.textContent;
const failing = () => {
  throw { kind: 'trackitUnreachable' };
};

test('the list says what came out, and the sidebar how much of it is new', async () => {
  open();

  expect(await row(0)).toHaveTextContent(
    'Northern LightsSeason 3, episode 6 is out: The Quiet Hour20 minutes agoNew',
  );
  // A series without files here goes by the name of the website.
  expect(await row(1)).toHaveTextContent(
    /^Paper StringsSeason 3 has started: The Quiet Hour/,
  );
  expect(await row(2)).toHaveTextContent('In the words of the website.');
  expect(await row(2)).not.toHaveTextContent('New');
  expect(count()).toBe('2 new');
  expect(await row(0)).toHaveClass('raised');
  expect(await row(2)).toHaveClass('sunk');
});

test('pressing one marks it as read and opens its series', async () => {
  const { asked, user } = open();

  await user.click(await screen.findByRole('button', { name: 'Paper Strings' }));
  expect(asked.at(-1)).toEqual({
    command: 'mark_read',
    args: { which: { these: ['b'] } },
  });
  expect(count()).toBe('1 new');

  const [link] = await screen.findAllByRole('link', { name: 'Northern Lights' });
  await user.click(link as HTMLElement);
  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'Northern Lights',
  );
  expect(count()).toBeUndefined();
});

test('all are marked as read at once', async () => {
  const { asked, user } = open();

  await user.click(await screen.findByRole('button', { name: 'Mark all as read' }));

  expect(asked.at(-1)).toEqual({ command: 'mark_read', args: { which: 'all' } });
  expect(count()).toBeUndefined();
  expect(screen.queryByRole('button', { name: 'Mark all as read' })).toBeNull();
  expect(screen.queryByText('New')).not.toBeInTheDocument();
});

test('one can be deleted, and it comes back if that did not work', async () => {
  let works = true;
  const { asked, user } = open(NEWS, {
    answers: { delete_notices: () => (works ? undefined : failing()) },
  });

  await user.click(
    within(await row(0)).getByRole('button', { name: 'Delete this notification' }),
  );
  expect(asked.at(-1)).toEqual({
    command: 'delete_notices',
    args: { which: { these: ['a'] } },
  });
  expect(await rows()).toHaveLength(2);

  works = false;
  await user.click(
    within(await row(0)).getByRole('button', { name: 'Delete this notification' }),
  );
  expect(await screen.findByRole('alert')).toHaveTextContent(
    'Trackema can not be reached.',
  );
  expect(await rows()).toHaveLength(2);
});

test('several can be selected and deleted together', async () => {
  const { asked, user } = open();
  await user.click(await screen.findByRole('button', { name: 'Select' }));
  expect(screen.getByRole('button', { name: 'Delete 0' })).toBeDisabled();

  await user.click(screen.getByRole('checkbox', { name: 'Paper Strings' }));
  expect(screen.getByRole('button', { name: 'Delete 1' })).toBeEnabled();
  await user.click(screen.getByRole('button', { name: 'Select all' }));
  await user.click(within(await row(0)).getByRole('checkbox'));
  await user.click(screen.getByRole('button', { name: 'Delete 2' }));

  expect(asked.at(-1)).toEqual({
    command: 'delete_notices',
    args: { which: { these: ['b', 'c'] } },
  });
  expect(await rows()).toHaveLength(1);
  expect(screen.getByRole('button', { name: 'Select' })).toBeVisible();
  expect(screen.queryByRole('checkbox')).not.toBeInTheDocument();
});

test('each series has the switch of the website, by its name', async () => {
  const { asked, user } = open();
  const card = within(await screen.findByRole('region', { name: 'New episodes of' }));

  const switches = card.getAllByRole('switch');
  expect(switches.map((one) => one.getAttribute('aria-label'))).toEqual([
    'New episodes of Northern Lights',
    'New episodes of Tide Pool',
  ]);
  expect(switches[0]).toBeChecked();
  expect(switches[1]).not.toBeChecked();
  expect(card.getByText('1 more series is on your Trackema list.')).toBeVisible();

  await user.click(switches[1] as HTMLElement);
  expect(asked.at(-1)).toEqual({
    command: 'switch_series',
    args: { series: TIDE, name: 'Tide Pool', isOn: true },
  });
  expect(switches[1]).toBeChecked();
});

test('the page of a series has the same switch, and says when it did not work', async () => {
  const { user, asked } = open(NEWS, {
    address: '#/series/title/northernlights?year=2015',
    answers: { switch_series: failing },
  });
  const toggle = await screen.findByRole('switch', {
    name: 'Notify me of new episodes',
  });
  expect(toggle).toBeChecked();

  await user.click(toggle);
  expect(asked.at(-1)).toEqual({
    command: 'switch_series',
    args: { series: LIGHTS, name: 'Northern Lights', isOn: false },
  });
  expect(await screen.findByRole('alert')).toHaveTextContent(/can not be reached/);
  expect(toggle).toBeChecked();
  // It is said where it happened, and not everywhere.
  await user.click(screen.getByRole('link', { name: /^Notifications/ }));
  await rows();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

test('a switch that is turned on the website turns here too', async () => {
  const { rust } = open(NEWS, { address: '#/series/title/northernlights?year=2015' });
  const toggle = await screen.findByRole('switch');
  expect(toggle).toBeChecked();

  // Turned off on the website.
  await rust.tellsNews({
    ...NEWS,
    switches: [{ series: LIGHTS, isOn: false, name: null }],
  });
  expect(toggle).not.toBeChecked();
});

test('a series that is not in the account has no switch', async () => {
  open({ ...NEWS, switches: [] }, { address: '#/series/title/northernlights?year=2015' });

  await screen.findByRole('heading', { level: 1, name: 'Northern Lights' });
  expect(screen.queryByRole('switch')).not.toBeInTheDocument();
});

test('what is new shows by itself, on every page', async () => {
  const { rust } = open({ ...NEWS, unread: 0, notices: [] }, { address: '#/' });
  expect(await screen.findByRole('link', { name: 'Notifications' })).toBeVisible();
  expect(count()).toBeUndefined();

  await rust.tellsNews({ ...NEWS, unread: 120 });

  expect(count()).toBe('120 new');
  expect(screen.getByText('99+')).toBeVisible();
});

test('a notification of Windows opens the page', async () => {
  const { rust } = open(NEWS, { address: '#/' });
  await screen.findByRole('link', { name: 'Home' });

  await rust.opensNotices();

  expect(
    await screen.findByRole('heading', { level: 1, name: 'Notifications' }),
  ).toBeVisible();
});

test('without an account it leads to the login, and with an old website it says so', async () => {
  const { rust, user } = open({ ...NEWS, canNotify: false }, { account: SIGNED_OUT });
  expect(await screen.findByText('Hear when a new episode is out')).toBeVisible();

  await rust.becomes(signedIn());
  expect(screen.getByText('Trackema can not do this yet')).toBeVisible();
  await rust.becomes(SIGNED_OUT);
  await user.click(screen.getByRole('link', { name: 'Go to Settings' }));

  expect(
    await screen.findByRole('button', { name: 'Log in with Trackema' }),
  ).toBeVisible();
});

test('an empty list says what will come', async () => {
  open({ ...NEWS, unread: 0, notices: [], switches: [] });

  expect(await screen.findByText('Nothing new yet')).toBeVisible();
  expect(screen.queryByRole('button', { name: 'Select' })).not.toBeInTheDocument();
  expect(screen.getByText(/^Series that are on your Trackema list/)).toBeVisible();
});

test('Settings turns the notifications of Windows off, and nothing else', async () => {
  const { asked, user } = open(NEWS, { address: '#/settings' });
  const toggle = await screen.findByRole('switch', {
    name: 'Show new episodes as Windows notifications',
  });
  expect(toggle).toHaveAccessibleDescription(/still show in Forgaya and on Trackema/);

  await user.click(toggle);

  expect(asked.at(-1)).toEqual({ command: 'show_on_desktop', args: { shows: false } });
  expect(toggle).not.toBeChecked();
  expect(count()).toBe('2 new');
});

const at = (time: string) => new Date(`2026-12-30T${time}`).getTime();
const DAY = 24 * 60 * 60_000;

test.each([
  [at('11:59:30'), 'Just now'],
  [at('11:59:00'), '1 minute ago'],
  [at('00:30:00'), '11 hours ago'],
  [at('23:30:00') - DAY, 'Yesterday'],
  [at('23:30:00') - 3 * DAY, '3 days ago'],
  [at('08:00:00') - 7 * DAY, 'Last week'],
  [at('08:00:00') - 15 * DAY, '2 weeks ago'],
])('when it came out: %i is %s', async (madeAt, words) => {
  vi.useFakeTimers({ toFake: ['Date'], now: at('12:00:00') });

  open({ ...NEWS, notices: [notice('a', { madeAt })] });

  await waitFor(async () => expect(await row(0)).toHaveTextContent(words));
  await act(async () => {});
});
