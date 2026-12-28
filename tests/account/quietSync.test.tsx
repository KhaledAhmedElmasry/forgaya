import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Library, Movie, Watch } from '@/shared/bridge/library';
import { openApp } from '../app/openApp';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  series,
  UNTOUCHED,
} from '../setup/rust';
import { madeUpAccount, now, signedIn } from '../setup/trackit';
import { madeUpVlc } from '../setup/vlc';

const stoppedAt = (seconds: number, changedAt: number): Watch => ({
  ...UNTOUCHED,
  position: { seconds, length: 6000 },
  changedAt,
});
const shelf = (...movies: Movie[]) =>
  madeUpLibrary({ movies: movies.map((movie) => ({ movie })) });

/** Opens a page of the app, and lets a sync bring another library. */
async function openPage(address: string, first: Library) {
  const rust = madeUpAccount(signedIn());
  const vlc = madeUpVlc();
  let saved = first;
  rustAnswers({
    library: () => saved,
    check_library: () => NOTHING_NEW,
    follow_account: rust.follow_account,
    play_video: vlc.play_video,
  });
  const user = userEvent.setup();
  openApp(address);

  const sync = async (next: Library) => {
    saved = next;
    await rust.changesLibrary();
  };
  return { rust, vlc, user, sync };
}

const main = () => screen.getByRole('main');

test('a mark from the account shows on the shelf, and the page stays where it is', async () => {
  // More than a shelf shows in its first moment.
  const tides = Array.from({ length: 150 }, (_, index) => movie(`Tide ${index}`, 2000));
  const { sync } = await openPage('#/movies', shelf(...tides));
  // All of them take a moment to draw, and longer on a busy computer.
  const last = await screen.findByLabelText('Tide 149 2000', {}, { timeout: 5000 });
  act(() => last.focus());
  main().scrollTop = 4000;

  await sync(
    shelf(
      ...tides.map((tide, index) =>
        index === 7 ? { ...tide, watch: { ...UNTOUCHED, watched: true } } : tide,
      ),
    ),
  );

  await waitFor(() =>
    expect(main().querySelectorAll('li')[7]).toHaveTextContent('Watched'),
  );
  expect(main().querySelectorAll('li')).toHaveLength(150);
  expect(last).toHaveFocus();
  expect(main().scrollTop).toBe(4000);
});

test('a new order in Continue watching leaves the keyboard on the same title', async () => {
  const boats = movie('Paper Boats', 2011, { watch: stoppedAt(600, now() - 50) });
  const kites = movie('Paper Kites', 2012, { watch: stoppedAt(600, now() - 90) });
  const { sync } = await openPage('#/', shelf(boats, kites));
  const cards = () =>
    within(screen.getByRole('region', { name: 'Continue watching' }))
      .getAllByRole('link')
      .map((link) => link.getAttribute('aria-label') ?? link.textContent);
  await waitFor(() => expect(cards()[0]).toMatch(/^Paper Boats/));
  const card = within(
    screen.getByRole('region', { name: 'Continue watching' }),
  ).getByRole('link', { name: /^Paper Kites/ });
  act(() => card.focus());

  await sync(shelf(boats, { ...kites, watch: stoppedAt(900, now()) }));

  await waitFor(() => expect(cards()[0]).toMatch(/^Paper Kites/));
  expect(card).toHaveFocus();
});

test('a question stays about the title it was asked for', async () => {
  const copies = [
    { path: 'Paper Boats 720p.mkv', size: 1 },
    { path: 'Paper Boats 1080p.mkv', size: 2 },
  ];
  const boats = movie('Paper Boats', 2011, {
    watch: stoppedAt(600, now() - 50),
    versions: copies,
  });
  const kites = movie('Paper Kites', 2012);
  const { sync, user, vlc } = await openPage('#/', shelf(boats, kites));
  await user.click(await screen.findByRole('button', { name: 'Continue' }));
  const dialog = await screen.findByRole('dialog');

  // On the website, the viewer went on with something else.
  await sync(shelf(boats, { ...kites, watch: stoppedAt(900, now()) }));
  await screen.findByRole('heading', { level: 1, name: 'Paper Kites', hidden: true });

  expect(dialog).toBeInTheDocument();
  await user.click(within(dialog).getByRole('button', { name: /1080p/ }));
  expect(vlc.last().request).toMatchObject({
    video: { title: boats.key, episode: null },
    version: 'Paper Boats 1080p.mkv',
  });
});

test('the question for the next episode stays open too', async () => {
  const tide = series(
    'Tide',
    2013,
    [{ number: 1, zips: 0, episodes: [episode(1), episode(2)] }],
    { next: { season: 1, episode: 1 } },
  );
  const { sync, user, vlc } = await openPage(
    '#/series',
    madeUpLibrary({ series: [tide] }),
  );
  await user.click(await screen.findByRole('link', { name: /^Tide/ }));
  await user.click(await screen.findByRole('button', { name: 'Play S1 E1' }));
  await act(async () => {
    vlc.last().opens();
    vlc.last().says({
      kind: 'closed',
      isFinished: true,
      next: { season: 1, episode: 2 },
    });
  });
  const dialog = await screen.findByRole('dialog', { name: 'Next episode' });
  const focused = document.activeElement;

  await sync(madeUpLibrary({ series: [{ ...tide, title: 'Tide Again' }] }));

  await waitFor(() => expect(dialog).toHaveTextContent('Tide Again'));
  expect(dialog).toBeInTheDocument();
  expect(focused).toHaveFocus();
});

test('a sync that fails says nothing outside Settings', async () => {
  const { rust } = await openPage('#/', shelf(movie('Paper Boats', 2011)));
  expect(await screen.findByText('Your library is ready')).toBeVisible();
  const before = document.body.innerHTML;

  await rust.becomes(
    signedIn({ state: 'failed', problem: { kind: 'trackitUnreachable' }, at: null }),
  );
  await rust.becomes({ state: 'signedOut', hasEnded: true });

  expect(document.body.innerHTML).toBe(before);
});
