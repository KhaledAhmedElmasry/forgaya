import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import type { MatchProgress } from '@/shared/bridge/titles';
import {
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
  set,
} from '../setup/rust';
import { wordsOf } from '../setup/words';
import { openApp } from './openApp';

const BOATS = 'C:\\data\\posters\\boats.jpg';
const posterOf = (card: HTMLElement) => card.querySelector('img');

test('a card shows its poster, and still shows its name when the picture is broken', async () => {
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [
          { movie: movie('Old Reel', null) },
          { movie: movie('Paper Boats', 2011, { poster: BOATS }) },
        ],
      }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies');

  const [reel, boats] = await screen.findAllByRole('listitem');
  expect(posterOf(reel as HTMLElement)).toBeNull();
  const poster = posterOf(boats as HTMLElement);
  expect(poster?.src).toBe(`http://asset.localhost/${encodeURIComponent(BOATS)}`);

  fireEvent.error(poster as HTMLImageElement);
  expect(posterOf(boats as HTMLElement)).toBeNull();
  expect(boats).toHaveTextContent('Paper Boats2011');
});

test('a card without a picture carries its name where the picture would be', async () => {
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [
          { movie: movie('Old Reel', null) },
          { movie: movie('Paper Boats', 2011, { poster: BOATS }) },
          { movie: movie('مدينة الأحلام', 1980) },
        ],
      }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies');

  const cards = await screen.findAllByRole('link', { name: /Reel|Boats|الأحلام/ });
  const cover = (name: string) =>
    cards
      .find((card) => card.getAttribute('aria-label')?.startsWith(name))
      ?.querySelector('[data-cover]');

  expect(cover('Old Reel')).toHaveTextContent('Old Reel');
  expect(cover('مدينة الأحلام')?.querySelector('[dir]')).toHaveAttribute('dir', 'auto');
  expect(cover('Paper Boats')).toBeNull();
  // A screen reader hears the name once.
  expect(cover('Old Reel')).toHaveAttribute('aria-hidden', 'true');
});

test('a set says which parts are missing, in the order they came out', async () => {
  const lantern = set(
    'Lantern',
    [movie('Lantern', 2001), movie('Lantern III', 2007)],
    [
      { title: 'Lantern II', year: 2004, poster: null },
      { title: 'Lantern IV', year: 2012, poster: null },
    ],
  );
  rustAnswers({
    library: () => madeUpLibrary({ movies: [lantern] }),
    check_library: () => NOTHING_NEW,
  });
  const user = userEvent.setup();
  openApp('#/movies');

  await user.click(
    await screen.findByRole('link', { name: 'Lantern 2 movies, 2 parts missing' }),
  );

  const cards = await screen.findAllByRole('listitem');
  expect(cards.map(wordsOf)).toEqual([
    'Lantern2001',
    'Lantern II2004You don’t have this part',
    'Lantern III2007',
    'Lantern IV2012You don’t have this part',
  ]);
  expect(within(cards[1] as HTMLElement).queryByRole('link')).not.toBeInTheDocument();
});

test('one movie of a set is a set with missing parts', async () => {
  const lantern = set(
    'Lantern',
    [movie('Lantern', 2001)],
    [{ title: 'Lantern II', year: 2004, poster: null }],
  );
  rustAnswers({
    library: () => madeUpLibrary({ movies: [lantern] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies');

  expect(
    await screen.findByRole('link', { name: 'Lantern 1 movie, 1 part missing' }),
  ).toBeVisible();
});

test('names and posters are fetched after the scan, and join the library', async () => {
  let isMatched = false;
  let finish = () => {};
  let report = (_progress: { done: number; total: number }) => {};
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [
          {
            movie: isMatched
              ? movie('Paper Boats: The Film', 2011)
              : movie('paper boats', 2011),
          },
        ],
      }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: (args) => {
      const { progress } = args as { progress: { onmessage: typeof report } };
      report = (step) => progress.onmessage(step);
      return new Promise((resolve) => {
        finish = () => {
          isMatched = true;
          resolve({ done: 5, total: 5 });
        };
      });
    },
  });
  const user = userEvent.setup();
  openApp();
  await screen.findByText('1 movie and 0 series');

  await waitFor(() => {
    act(() => report({ done: 2, total: 5 }));
    expect(screen.getByRole('status')).toHaveTextContent(
      'Getting names and pictures: 2 of 5',
    );
  });
  finish();
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());

  await user.click(screen.getByRole('link', { name: 'Movies' }));
  expect(
    await screen.findByRole('link', { name: 'Paper Boats: The Film 2011' }),
  ).toBeVisible();
});

test('a series shows its poster and the name of TMDB', async () => {
  rustAnswers({
    library: () =>
      madeUpLibrary({
        series: [series('Tide', 2013, [season(1, [1])], { poster: BOATS })],
      }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/series');

  const card = await screen.findByRole('link', { name: 'Tide 2013' });
  expect(posterOf(card)).not.toBeNull();
});

test('a picture that comes after the card shows as soon as it is there', async () => {
  let finish = () => {};
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [{ movie: movie('Paper Boats', 2011, { poster: BOATS }) }],
      }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () =>
      new Promise((resolve) => {
        finish = () => resolve({ done: 1, total: 1 });
      }),
  });
  openApp('#/movies');
  const card = await screen.findByRole('listitem');
  fireEvent.error(posterOf(card) as HTMLImageElement);
  expect(posterOf(card)).toBeNull();

  finish();

  await waitFor(() => expect(posterOf(card)).not.toBeNull());
});

test('the progress of the matching does not draw every card again', async () => {
  let report = (_step: MatchProgress) => {};
  const isMatching = vi.fn();
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [{ movie: movie('Paper Boats', 2011, { poster: BOATS }) }],
      }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: (args) => {
      const { progress } = args as { progress: { onmessage: typeof report } };
      report = (step) => progress.onmessage(step);
      isMatching();
      return new Promise(() => {});
    },
  });
  openApp('#/movies');
  await screen.findByRole('link', { name: 'Paper Boats 2011' });
  await waitFor(() => expect(isMatching).toHaveBeenCalled());

  // A card asks for the address of its poster each time it is drawn.
  const draws = vi.spyOn(Reflect.get(window, '__TAURI_INTERNALS__'), 'convertFileSrc');
  for (let done = 1; done <= 20; done += 1) {
    act(() => report({ done, total: 20 }));
  }

  expect(draws).not.toHaveBeenCalled();
});

test('two missing parts of the same name and year are two cards', async () => {
  const complaints = vi.spyOn(console, 'error');
  const parts = ['C:\\data\\posters\\1.jpg', null].map((poster) => ({
    title: 'Lantern Shorts',
    year: 2004,
    poster,
  }));
  rustAnswers({
    library: () =>
      madeUpLibrary({ movies: [set('Lantern', [movie('Lantern', 2001)], parts)] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies/sets/folder%20Lantern');

  expect(await screen.findAllByText('Lantern Shorts')).toHaveLength(2);
  expect(complaints).not.toHaveBeenCalled();
});

test('a movie whose name has only signs can be opened', async () => {
  const signs = movie('$', 1971);
  signs.key.name = '';
  rustAnswers({
    library: () => madeUpLibrary({ movies: [{ movie: signs }] }),
    check_library: () => NOTHING_NEW,
  });
  const user = userEvent.setup();
  openApp('#/movies');

  await user.click(await screen.findByRole('link', { name: '$ 1971' }));

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('$');
});

test('a page opens at its top, also from far down the shelf', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] }),
    check_library: () => NOTHING_NEW,
  });
  const user = userEvent.setup();
  openApp('#/movies');
  const card = await screen.findByRole('link', { name: 'Paper Boats 2011' });
  screen.getByRole('main').scrollTop = 4000;

  await user.click(card);

  expect(await screen.findByRole('button', { name: 'Play' })).toBeVisible();
  expect(screen.getByRole('main').scrollTop).toBe(0);
});

test('a screen reader hears which cards need help', async () => {
  const unsure = movie('Loose Ends', null, { state: 'unsure' });
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [
          { movie: unsure },
          set('Lantern', [movie('Lantern', 2001), { ...unsure, path: 'other.mkv' }]),
        ],
      }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies');

  for (const name of ['Loose Ends', 'Lantern 2 movies']) {
    expect(await screen.findByRole('link', { name })).toHaveAccessibleDescription(
      'Needs your help',
    );
  }
});
