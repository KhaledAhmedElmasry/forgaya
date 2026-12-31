import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Movie, Watch } from '@/shared/bridge/library';
import { PlayButton } from '@/shared/playing/PlayButton';
import { madeUpLibrary, movie, UNTOUCHED } from '../setup/rust';
import { openWithMovies } from './openPlaying';

const SMALL = { path: 'D:\\Films\\Paper Boats 720p.mkv', size: 734_003_200 };
const LARGE = { path: 'D:\\Films\\Paper.Boats.2011.1080p.mkv', size: 8_804_682_956 };
const STARTED: Watch = {
  ...UNTOUCHED,
  position: { seconds: 600, length: 6000 },
  changedAt: 50,
};

/** One button for each movie, named after it. */
const button = ({ key, title, watch, versions }: Movie) => (
  <PlayButton video={{ title: key, episode: null }} watch={watch} versions={versions}>
    {`Play ${title}`}
  </PlayButton>
);
const openWith = (...movies: Movie[]) =>
  openWithMovies(madeUpLibrary({ movies: movies.map((movie) => ({ movie })) }), button);
const boats = (known: Partial<Movie> = {}) => movie('Paper Boats', 2011, known);

test('pressing it plays the video, and it says so until VLC closes', async () => {
  const { vlc } = await openWith(boats(), movie('Copper Tide', 1999));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));

  expect(vlc.last().request).toEqual({
    video: { title: boats().key, episode: null },
    version: boats().versions[0]?.path,
    fromStart: false,
  });
  const open = screen.getByRole('button', { name: 'Playing in VLC' });
  expect(open).toHaveAttribute('aria-disabled', 'true');
  // The keyboard stays where it was.
  expect(open).toHaveFocus();
  await user.click(open);
  await user.keyboard('{Enter}');
  expect(vlc.plays).toHaveLength(1);
  expect(screen.getByRole('button', { name: 'Play Copper Tide' })).toBeEnabled();

  act(() => vlc.last().says({ kind: 'closed', isFinished: false, next: null }));
  expect(screen.getByRole('button', { name: 'Play Paper Boats' })).toHaveFocus();
});

test('another video can be played while one is open', async () => {
  const { vlc } = await openWith(boats(), movie('Copper Tide', 1999));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));
  vlc.last().opens();
  await user.click(screen.getByRole('button', { name: 'Play Copper Tide' }));

  expect(vlc.plays).toHaveLength(2);
  expect(screen.getByRole('button', { name: 'Play Paper Boats' })).toBeEnabled();
  expect(screen.getAllByRole('button', { name: 'Playing in VLC' })).toHaveLength(1);
});

test('a started video can be played from the beginning too', async () => {
  const { vlc } = await openWith(boats({ watch: STARTED }), movie('Copper Tide', 1999));
  const user = userEvent.setup();

  const fromStart = screen.getByRole('button', { name: 'Play from the beginning' });
  await user.click(fromStart);

  expect(vlc.last().request).toMatchObject({ fromStart: true });
  await waitFor(() => expect(fromStart).not.toBeInTheDocument());
  // What was pressed is gone, so the keyboard is on the button beside it.
  expect(screen.getByRole('button', { name: 'Playing in VLC' })).toHaveFocus();
});

test('with two copies it asks which one, with what tells them apart', async () => {
  const { vlc } = await openWith(boats({ versions: [SMALL, LARGE] }));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));

  expect(vlc.plays).toHaveLength(0);
  const dialog = screen.getByRole('dialog', { name: 'Which copy do you want to play?' });
  const copies = within(within(dialog).getByRole('list')).getAllByRole('button');
  expect(copies.map((copy) => copy.textContent)).toEqual([
    '720p700 MBPaper Boats 720p.mkv',
    '1080p8.2 GBPaper.Boats.2011.1080p.mkv',
  ]);
  expect(within(dialog).getByRole('button', { name: 'Cancel' })).toBeVisible();
  expect(copies[0]).toHaveFocus();

  await user.tab();
  await user.keyboard('{Enter}');

  expect(vlc.last().request).toMatchObject({ version: LARGE.path, fromStart: false });
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(screen.getByRole('button', { name: 'Playing in VLC' })).toHaveFocus();
});

test('the question can be closed without playing', async () => {
  const { vlc } = await openWith(boats({ versions: [SMALL, LARGE] }));
  const user = userEvent.setup();
  const play = screen.getByRole('button', { name: 'Play Paper Boats' });

  await user.click(play);
  await user.click(screen.getByRole('button', { name: 'Cancel' }));
  expect(screen.queryByRole('dialog')).not.toBeInTheDocument();
  expect(play).toHaveFocus();

  await user.click(play);
  await user.keyboard('{Escape}');
  await waitFor(() => expect(screen.queryByRole('dialog')).not.toBeInTheDocument());
  expect(play).toHaveFocus();
  expect(vlc.plays).toHaveLength(0);
});

test('going on opens the copy that was used, without asking', async () => {
  const watch = { ...STARTED, version: LARGE.path };
  const { vlc } = await openWith(boats({ watch, versions: [SMALL, LARGE] }));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));

  expect(vlc.last().request).toMatchObject({ version: LARGE.path, fromStart: false });
});

test('it asks again when the copy that was used is gone', async () => {
  const watch = { ...STARTED, version: 'D:\\Films\\Gone.mkv' };
  const { vlc } = await openWith(boats({ watch, versions: [SMALL, LARGE] }));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));

  expect(vlc.plays).toHaveLength(0);
  expect(screen.getByRole('dialog')).toBeVisible();
});

test('from the beginning asks for the copy too, so another one can be picked', async () => {
  const watch = { ...STARTED, version: LARGE.path };
  const { vlc } = await openWith(boats({ watch, versions: [SMALL, LARGE] }));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play from the beginning' }));
  await user.click(screen.getByRole('button', { name: /^720p/ }));

  expect(vlc.last().request).toMatchObject({ version: SMALL.path, fromStart: true });
});

test('playing a finished movie again asks for the copy', async () => {
  const watch = { ...UNTOUCHED, watched: true, version: LARGE.path, changedAt: 50 };
  const { vlc } = await openWith(boats({ watch, versions: [SMALL, LARGE] }));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));

  expect(vlc.plays).toHaveLength(0);
  expect(screen.getByRole('dialog')).toBeVisible();
});

test('the only copy is named, because a file of two episodes can hold this one too', async () => {
  const watch = { ...STARTED, version: 'D:\\Films\\Gone.mkv' };
  const { vlc } = await openWith(boats({ watch, versions: [SMALL] }));
  const user = userEvent.setup();

  await user.click(screen.getByRole('button', { name: 'Play Paper Boats' }));

  expect(vlc.last().request).toMatchObject({ version: SMALL.path, fromStart: false });
});
