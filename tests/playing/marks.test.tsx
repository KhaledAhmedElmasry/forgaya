import { act, screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Movie } from '@/shared/bridge/library';
import { MarkButton } from '@/shared/playing/MarkButton';
import { WatchedMark } from '@/shared/playing/WatchedMark';
import { madeUpLibrary, movie, UNTOUCHED } from '../setup/rust';
import { openWithMovies } from './openPlaying';

const BOATS = movie('Paper Boats', 2011);
const TIDE = movie('Copper Tide', 1999);
const video = ({ key }: Movie) => ({ title: key, episode: null });
const library = () => madeUpLibrary({ movies: [{ movie: BOATS }, { movie: TIDE }] });

const mark = (movie: Movie) => (
  <WatchedMark video={video(movie)} watch={movie.watch} name={movie.title} />
);

test('pressing the circle marks a video at once, and pressing it again takes it back', async () => {
  const { asked } = await openWithMovies(library(), mark, () => new Promise(() => {}));
  const user = userEvent.setup();

  const circle = screen.getByRole('button', { name: 'Paper Boats' });
  expect(circle).not.toBePressed();
  expect(circle).toHaveAccessibleDescription('Mark as watched');
  await user.click(circle);

  expect(circle).toBePressed();
  expect(circle).toHaveAccessibleDescription('Mark as not watched');
  expect(screen.getByRole('button', { name: 'Copper Tide' })).not.toBePressed();
  expect(asked.at(-1)).toEqual({
    command: 'set_watched',
    args: { videos: [video(BOATS)], watched: true },
  });

  await user.keyboard(' ');
  expect(circle).not.toBePressed();
});

test('the circle goes back when the mark can not be saved', async () => {
  const { playing } = await openWithMovies(library(), mark, () => {
    throw { kind: 'savedDataUnusable', details: 'the disk is full' };
  });
  const user = userEvent.setup();
  const circle = screen.getByRole('button', { name: 'Paper Boats' });

  await user.click(circle);

  await waitFor(() => expect(circle).not.toBePressed());
  expect(playing.getState().problem).toMatchObject({ kind: 'savedDataUnusable' });
});

test('one button marks many videos, and then offers the way back', async () => {
  const both = [video(BOATS), video(TIDE)];
  const { rust, asked } = await openWithMovies(library(), ({ title, watch }) =>
    title === 'Paper Boats' ? <MarkButton videos={both} watched={watch.watched} /> : null,
  );
  const user = userEvent.setup();
  const watch = { ...UNTOUCHED, watched: true, changedAt: 9 };
  rust.saved = madeUpLibrary({
    movies: [{ movie: { ...BOATS, watch } }, { movie: { ...TIDE, watch } }],
  });

  await user.click(screen.getByRole('button', { name: 'Mark as watched' }));

  const back = await screen.findByRole('button', { name: 'Mark as not watched' });
  await user.click(back);
  const marks = asked.filter(({ command }) => command === 'set_watched');
  expect(marks.map(({ args }) => args)).toEqual([
    { videos: both, watched: true },
    { videos: both, watched: false },
  ]);
  await act(async () => {});
});

test('the button can have words of its own', async () => {
  await openWithMovies(library(), (movie) => (
    <MarkButton videos={[video(movie)]} watched={false}>
      {`Mark ${movie.title}`}
    </MarkButton>
  ));

  expect(screen.getByRole('button', { name: 'Mark Paper Boats' })).toBeVisible();
});
