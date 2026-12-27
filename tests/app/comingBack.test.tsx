import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Library } from '@/shared/bridge/library';
import {
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
  set,
  UNTOUCHED,
} from '../setup/rust';
import { openApp } from './openApp';

const LIBRARY = madeUpLibrary({
  movies: [
    { movie: movie('Copper Tide', 1999) },
    set('Lantern', [movie('Lantern', 2001), movie('Lantern II', 2004)]),
    { movie: movie('Paper Boats', 2011) },
  ],
  series: [series('Tide', 2013, [season(1, [1])])],
});

function openWith(address: string, library: Library = LIBRARY) {
  rustAnswers({ library: () => library, check_library: () => NOTHING_NEW });
  openApp(address);
  return userEvent.setup();
}

const main = () => screen.getByRole('main');
const title = () => screen.findByRole('heading', { level: 1 });
const card = (name: string) => screen.findByRole('link', { name });
const inSidebar = (name: string) =>
  within(screen.getByRole('navigation', { name: 'Main' })).getByRole('link', { name });

test('coming back from a movie lands where the viewer was', async () => {
  const user = openWith('#/movies');
  const boats = await card('Paper Boats 2011');
  main().scrollTop = 4000;

  await user.click(boats);
  expect(await title()).toHaveTextContent('Paper Boats');
  expect(main().scrollTop).toBe(0);
  await user.click(screen.getByRole('link', { name: 'All movies' }));

  expect(await title()).toHaveTextContent('Movies');
  expect(main().scrollTop).toBe(4000);
});

test('the back key of the window lands there too', async () => {
  const user = openWith('#/series');
  const tide = await card('Tide 2013');
  main().scrollTop = 900;
  await user.click(tide);
  expect(await title()).toHaveTextContent('Tide');

  window.history.back();

  await waitFor(() => expect(main().scrollTop).toBe(900));
  expect(await title()).toHaveTextContent('Series');
});

test('from a movie of a set, back to the set, and from there to the shelf', async () => {
  const user = openWith('#/movies');
  const lantern = await card('Lantern 2 movies');
  main().scrollTop = 700;
  await user.click(lantern);
  const second = await card('Lantern II 2004');
  main().scrollTop = 300;

  await user.click(second);
  await user.click(await card('Lantern'));
  expect(await card('Lantern II 2004')).toBeVisible();
  expect(main().scrollTop).toBe(300);
  await user.click(screen.getByRole('link', { name: 'All movies' }));

  expect(await title()).toHaveTextContent('Movies');
  expect(main().scrollTop).toBe(700);
});

test('a shelf opened from the sidebar starts at the top', async () => {
  const user = openWith('#/movies');
  await card('Paper Boats 2011');
  main().scrollTop = 4000;

  await user.click(inSidebar('Series'));
  await user.click(inSidebar('Movies'));

  expect(await title()).toHaveTextContent('Movies');
  expect(main().scrollTop).toBe(0);
});

test('the keyboard goes on from the new page, and back from the card it left', async () => {
  const user = openWith('#/movies');
  (await card('Paper Boats 2011')).focus();

  await user.keyboard('{Enter}');
  await waitFor(async () => expect(await title()).toHaveTextContent('Paper Boats'));
  expect(await title()).toHaveFocus();
  screen.getByRole('link', { name: 'All movies' }).focus();
  await user.keyboard('{Enter}');

  expect(await card('Paper Boats 2011')).toHaveFocus();
});

test('of two links to one page, the keyboard comes back to the one it pressed', async () => {
  const watch = { ...UNTOUCHED, position: { seconds: 60, length: 6000 }, changedAt: 9 };
  const boats = movie('Paper Boats', 2011, { watch });
  const kites = movie('Kites', 2014, { addedAt: 5 });
  const user = openWith(
    '#/',
    madeUpLibrary({ movies: [{ movie: kites }, { movie: boats }] }),
  );
  // The banner leads there too, and stands before it.
  (await card('Paper Boats 2011')).focus();

  await user.keyboard('{Enter}');
  await waitFor(async () => expect(await title()).toHaveFocus());
  window.history.back();

  await waitFor(async () => expect(await card('Paper Boats 2011')).toHaveFocus());
});

test('back in the search, the keyboard goes on from the card it left', async () => {
  const user = openWith('#/search');
  await user.type(await screen.findByRole('searchbox'), 'boats');
  (await card('Paper Boats 2011')).focus();

  await user.keyboard('{Enter}');
  await user.click(await card('Back to search'));

  expect(await card('Paper Boats 2011')).toHaveFocus();
});
