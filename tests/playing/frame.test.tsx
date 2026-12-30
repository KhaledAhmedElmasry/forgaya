import { act, render, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { createMemoryRouter } from 'react-router';
import { expect, test } from 'vitest';
import { App } from '@/app/App';
import { AppShell } from '@/app/AppShell';
import { createAccountStore } from '@/shared/account/accountStore';
import type { Library, Problem } from '@/shared/bridge/library';
import type { PlayEvent } from '@/shared/bridge/playing';
import { createLibraryStore } from '@/shared/library/libraryStore';
import { usePlayingStore } from '@/shared/playing/PlayingContext';
import type { PlayingStore } from '@/shared/playing/playingStore';
import { createUpdatesStore } from '@/shared/updates/updatesStore';
import { noticeMark } from '../setup/noticeMark';
import {
  episode,
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  series,
} from '../setup/rust';
import { madeUpVlc } from '../setup/vlc';

const BOATS = movie('Paper Boats', 2011);
const TIDE = series(
  'Tide',
  2013,
  [
    { number: 1, zips: 0, episodes: [episode(1), episode(2, { title: 'Slack Water' })] },
    {
      number: 2,
      zips: 0,
      episodes: [
        episode(1, {
          versions: [
            { path: 'Tide 720p.mkv', size: 400_000_000 },
            { path: 'Tide 1080p.mkv', size: 2_000_000_000 },
          ],
        }),
      ],
    },
  ],
  { next: { season: 1, episode: 1 } },
);
const FULL = madeUpLibrary({ movies: [{ movie: BOATS }], series: [TIDE] });
const boats = { title: BOATS.key, episode: null };
const tide = (season: number, number: number) => ({
  title: TIDE.key,
  episode: { season, episode: number },
});

/** Pages are tested by themselves. This one gives the store, and a box to type in. */
function EmptyPage({ onStore }: { onStore: (playing: PlayingStore) => void }) {
  onStore(usePlayingStore());
  return <input type="search" />;
}

/** The frame of the app, around a page that has nothing on it. */
async function openFrame(saved: Library = FULL) {
  const rust = { saved };
  const vlc = madeUpVlc();
  rustAnswers({
    library: () => rust.saved,
    check_library: () => NOTHING_NEW,
    play_video: vlc.play_video,
  });
  const library = createLibraryStore();
  library.open();

  const held: { playing: PlayingStore | null } = { playing: null };
  const page = (
    <EmptyPage
      onStore={(playing) => {
        held.playing = playing;
      }}
    />
  );
  const router = createMemoryRouter([
    { element: <AppShell />, children: [{ path: '*', element: page }] },
  ]);
  const account = createAccountStore(library, createUpdatesStore());
  render(
    <App
      router={router}
      library={library}
      account={account}
      updates={createUpdatesStore()}
    />,
  );
  await waitFor(() => expect(library.getState().library).toBe(saved));

  const play = (video: typeof boats | ReturnType<typeof tide>) =>
    act(async () => {
      held.playing?.play({ video, version: null, fromStart: false });
      vlc.last().opens();
    });
  const say = (event: PlayEvent) => act(async () => vlc.last().says(event));
  return { rust, vlc, library, play, say };
}

const at = (seconds: number, length: number): PlayEvent => ({
  kind: 'at',
  position: { seconds, length },
});
const finished = (season: number, number: number): PlayEvent => ({
  kind: 'closed',
  isFinished: true,
  next: { season, episode: number },
});

test('every page says what plays and how far it is, until VLC closes', async () => {
  const { play, say } = await openFrame();
  const user = userEvent.setup();
  expect(screen.queryByRole('region', { name: 'Playing in VLC' })).toBeNull();

  await play(tide(1, 2));
  const bar = screen.getByRole('region', { name: 'Playing in VLC' });
  expect(bar).toHaveTextContent('Tide');
  expect(bar).toHaveTextContent('S1 E2');

  await say(at(1660, 2770));
  expect(bar).toHaveTextContent('27:40 of 46:10');
  await user.click(screen.getByRole('link', { name: 'Movies' }));
  expect(screen.getByRole('region', { name: 'Playing in VLC' })).toBeVisible();

  await say({ kind: 'closed', isFinished: false, next: null });
  expect(screen.queryByRole('region', { name: 'Playing in VLC' })).toBeNull();
});

test('two episodes in one file, and specials, are named as on their page', async () => {
  const seasons = [
    { number: 0, zips: 0, episodes: [episode(1), episode(2)] },
    { number: 1, zips: 0, episodes: [episode(1), episode(2, { last: 3 })] },
  ];
  const { play, say } = await openFrame(
    madeUpLibrary({ series: [series('Tide', 2013, seasons)] }),
  );
  const user = userEvent.setup();
  const bar = () => screen.getByRole('region', { name: 'Playing in VLC' });

  await play(tide(1, 2));
  expect(bar()).toHaveTextContent('S1 E2–3');
  await play(tide(1, 1));
  await say(finished(1, 2));
  expect(screen.getByRole('dialog')).toHaveTextContent('S1 E2–3');
  await user.click(screen.getByRole('button', { name: 'Close' }));

  await play(tide(0, 1));
  expect(bar()).toHaveTextContent('Special 1');
  await say(finished(0, 2));
  expect(screen.getByRole('dialog')).toHaveTextContent('Special 2');
});

test('a title that gets its real name while it plays is called by it', async () => {
  const { rust, library, play } = await openFrame();
  await play(boats);
  rust.saved = madeUpLibrary({ movies: [{ movie: { ...BOATS, title: 'Papierboote' } }] });

  await act(() => library.reload());

  const bar = screen.getByRole('region', { name: 'Playing in VLC' });
  expect(bar).toHaveTextContent('Papierboote');
});

test('a video that left the library while it plays keeps its name', async () => {
  const { rust, library, play } = await openFrame();
  await play(tide(1, 2));
  rust.saved = madeUpLibrary();

  await act(() => library.reload());

  const bar = screen.getByRole('region', { name: 'Playing in VLC' });
  expect(bar).toHaveTextContent('Tide');
  expect(bar).toHaveTextContent('S1 E2');
});

test('a damaged video says that its minutes can not be saved', async () => {
  const { play, say } = await openFrame();

  await play(boats);
  await say({ kind: 'noLength' });

  expect(screen.getByRole('status')).toHaveTextContent(
    'This file does not say how long it is, so its minutes can not be saved. It may be damaged.',
  );
  expect(noticeMark(screen.getByRole('status'))).toBe('warning');
});

test.each<[Problem, string]>([
  [{ kind: 'vlcMissing' }, 'VLC is not on this computer.'],
  [{ kind: 'vlcFailed', details: 'it stopped' }, 'VLC could not play this: it stopped.'],
  [{ kind: 'videoMissing', path: 'E:\\Boats.mkv' }, 'E:\\Boats.mkv is not there.'],
])('it says in words what went wrong: %o', async (problem, words) => {
  const { play, say } = await openFrame();
  const user = userEvent.setup();

  await play(boats);
  await say({ kind: 'failed', problem });

  const alert = screen.getByRole('alert');
  expect(alert).toHaveTextContent(words);
  expect(noticeMark(alert)).toBe('danger');
  await user.click(screen.getByRole('button', { name: 'Close' }));
  expect(alert).not.toBeInTheDocument();
});

test('after an episode the next one waits, and never starts by itself', async () => {
  const { vlc, play, say } = await openFrame();
  const user = userEvent.setup();
  await play(tide(1, 1));

  await say(finished(1, 2));

  const dialog = screen.getByRole('dialog', { name: 'Next episode' });
  expect(dialog).toHaveTextContent('Tide');
  expect(dialog).toHaveTextContent('S1 E2, Slack Water');
  expect(vlc.plays).toHaveLength(1);
  expect(within(dialog).getByRole('button', { name: 'Play' })).toHaveFocus();

  await user.keyboard('{Enter}');
  expect(vlc.last().request).toEqual({
    video: tide(1, 2),
    version: 'Episode 2.mkv',
    fromStart: false,
  });
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('the next episode can be left for later', async () => {
  const { vlc, play, say } = await openFrame();
  const user = userEvent.setup();

  await play(tide(1, 1));
  await say(finished(1, 2));
  await user.click(screen.getByRole('button', { name: 'Close' }));
  expect(screen.queryByRole('dialog')).toBeNull();

  await play(tide(1, 1));
  await say(finished(1, 2));
  await user.keyboard('{Escape}');
  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
  expect(vlc.plays).toHaveLength(2);
});

test('the next episode waits while the viewer is typing', async () => {
  const { vlc, play, say } = await openFrame();
  const user = userEvent.setup();
  await play(tide(1, 1));
  const box = within(screen.getByRole('main')).getByRole('searchbox');

  await user.type(box, 'paper');
  await say(finished(1, 2));
  await user.keyboard(' boats');

  expect(box).toHaveValue('paper boats');
  expect(screen.queryByRole('dialog')).toBeNull();
  expect(await screen.findByRole('dialog', {}, { timeout: 4000 })).toBeVisible();
  expect(vlc.plays).toHaveLength(1);
});

test('a next episode with two copies asks which one, and can go back', async () => {
  const { vlc, play, say } = await openFrame();
  const user = userEvent.setup();
  await play(tide(1, 2));
  await say(finished(2, 1));
  expect(screen.getByRole('dialog')).toHaveTextContent('S2 E1');

  await user.click(screen.getByRole('button', { name: 'Play' }));
  expect(screen.getAllByRole('dialog')).toHaveLength(2);
  await user.keyboard('{Escape}');
  await waitFor(() => expect(screen.getAllByRole('dialog')).toHaveLength(1));
  expect(screen.getByRole('dialog', { name: 'Next episode' })).toBeVisible();

  await user.click(screen.getByRole('button', { name: 'Play' }));
  await user.click(screen.getByRole('button', { name: /^1080p/ }));
  expect(vlc.last().request).toMatchObject({
    video: tide(2, 1),
    version: 'Tide 1080p.mkv',
  });
  expect(screen.queryByRole('dialog')).toBeNull();
});

test('nothing comes in the way when a movie or a whole series is finished', async () => {
  const { play, say } = await openFrame();

  await play(boats);
  await say({ kind: 'closed', isFinished: true, next: null });

  expect(screen.queryByRole('dialog')).toBeNull();
});

test('a next episode that left the library is not offered', async () => {
  const { rust, play, say } = await openFrame();
  await play(tide(1, 1));
  rust.saved = madeUpLibrary({ movies: [{ movie: BOATS }] });

  await say(finished(1, 2));

  await waitFor(() => expect(screen.queryByRole('dialog')).toBeNull());
});
