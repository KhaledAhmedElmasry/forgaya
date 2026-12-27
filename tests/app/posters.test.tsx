import { act, fireEvent, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import {
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
  set,
} from '../setup/rust';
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
  expect(cards.map((card) => card.textContent)).toEqual([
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
      'Getting names and posters: 2 of 5',
    );
  });
  finish();
  await waitFor(() => expect(screen.queryByRole('status')).not.toBeInTheDocument());

  await user.click(screen.getByRole('link', { name: 'Movies' }));
  expect(await screen.findByText('Paper Boats: The Film')).toBeVisible();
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

  const row = await screen.findByRole('button', { name: /^Tide/ });
  expect(posterOf(row)).not.toBeNull();
});
