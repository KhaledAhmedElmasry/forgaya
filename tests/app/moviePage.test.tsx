import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Movie, MovieCard, Watch } from '@/shared/bridge/library';
import {
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  set,
  UNTOUCHED,
} from '../setup/rust';
import { openApp } from './openApp';

const PAGE = '#/movies/title/thelongferry?year=2019';
const WATCHED: Watch = { ...UNTOUCHED, watched: true, changedAt: 100 };
const stoppedAt = (seconds: number, length: number): Watch => ({
  ...UNTOUCHED,
  position: { seconds, length },
  changedAt: 200,
});

const ferry = (known: Partial<Movie> = {}) => movie('The Long Ferry', 2019, known);

function openWith(
  address: string,
  movies: () => MovieCard[],
  answers: Parameters<typeof rustAnswers>[0] = {},
) {
  const asked = rustAnswers({
    library: () => madeUpLibrary({ movies: movies() }),
    check_library: () => NOTHING_NEW,
    ...answers,
  });
  openApp(address);
  return asked;
}

test('the page of a movie says what it is, and plays it', async () => {
  openWith(PAGE, () => [
    { movie: ferry({ minutes: 124, overview: 'A ferry that never lands.' }) },
  ]);

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'The Long Ferry',
  );
  expect(screen.getByText('2019, 2 h 4 min')).toBeVisible();
  expect(screen.getByText('A ferry that never lands.')).toBeVisible();
  expect(screen.getByRole('button', { name: 'Play' })).toBeVisible();
  expect(screen.queryByText(/left$/)).not.toBeInTheDocument();
});

test.each([
  [48, '48 min left'],
  [72, '1 h 12 left'],
  [120, '2 h left'],
  [0.2, '1 min left'],
])('a movie that was started says how much is left', async (minutes, says) => {
  openWith(PAGE, () => [{ movie: ferry({ watch: stoppedAt(600, 600 + minutes * 60) }) }]);

  expect(await screen.findByText(/ left$/)).toHaveTextContent(`, ${says}`);
  expect(screen.getByRole('button', { name: 'Continue' })).toBeVisible();
});

test('a movie can be marked as watched, and back', async () => {
  let watch = UNTOUCHED;
  const asked = openWith(PAGE, () => [{ movie: ferry({ watch }) }], {
    set_watched: (args) => {
      watch = (args as { watched: boolean }).watched ? WATCHED : UNTOUCHED;
    },
  });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Mark as watched' }));
  await user.click(await screen.findByRole('button', { name: 'Mark as not watched' }));

  expect(await screen.findByRole('button', { name: 'Mark as watched' })).toBeVisible();
  const videos = [{ title: ferry().key, episode: null }];
  expect(asked.filter(({ command }) => command === 'set_watched')).toEqual([
    { command: 'set_watched', args: { videos, watched: true } },
    { command: 'set_watched', args: { videos, watched: false } },
  ]);
});

test('a watched movie has a tick on its card, which a screen reader hears', async () => {
  openWith('#/movies', () => [
    { movie: ferry({ watch: WATCHED }) },
    { movie: movie('Paper Boats', 2011) },
    set('Lantern', [movie('Lantern', 2001, { watch: WATCHED })]),
    set('Tin', [movie('Tin', 2001, { watch: WATCHED }), movie('Tin II', 2004)]),
  ]);

  const describes = (name: string) => screen.getByRole('link', { name });
  await screen.findByRole('link', { name: 'The Long Ferry 2019' });
  expect(describes('The Long Ferry 2019')).toHaveAccessibleDescription('Watched');
  expect(describes('Paper Boats 2011')).not.toHaveAccessibleDescription();
  // A set has its tick when all of it that is here is watched.
  expect(describes('Lantern 1 movie')).toHaveAccessibleDescription('Watched');
  expect(describes('Tin 2 movies')).not.toHaveAccessibleDescription();
});

test('a movie that needs help leads to it, and every other to a wrong match', async () => {
  openWith(PAGE, () => [{ movie: ferry({ state: 'unsure' }) }], {
    has_tmdb_key: () => true,
    match_titles: () => ({ done: 0, total: 0 }),
    search_titles: () => [],
  });
  const user = userEvent.setup();

  await user.click(await screen.findByRole('link', { name: 'Needs your help' }));

  expect(await screen.findByRole('searchbox', { name: 'Search TMDB' })).toBeVisible();
});

test('the page follows a movie that turns out to be the same as another', async () => {
  const small = { path: 'Ferry 720p.mkv', size: 1 };
  const large = { path: 'Harbour to Harbour.mkv', size: 2 };
  const other = movie('Harbour to Harbour', null, { versions: [large] });
  let shelf = [{ movie: ferry({ versions: [small] }) }, { movie: other }];
  openWith(PAGE, () => shelf, {
    has_tmdb_key: () => true,
    match_titles: () => {
      const joined = { title: 'The Long Ferry', year: 2019, versions: [large, small] };
      shelf = [{ movie: { ...other, ...joined, backdrop: null } }];
      return { done: 2, total: 2 };
    },
  });

  await waitFor(() => expect(window.location.hash).toContain('harbourtoharbour'));

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'The Long Ferry',
  );
});
