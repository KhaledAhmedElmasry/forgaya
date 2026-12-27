import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { MatchProgress } from '@/shared/bridge/titles';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

const LIBRARY = () => madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] });
const names = async () =>
  within(await screen.findByRole('region', { name: 'Names and posters' }));

/** An answer of Rust that comes when the test says so. */
function later<T>() {
  let answer = (_value: T) => {};
  let refuse = (_problem: unknown) => {};
  const promise = new Promise<T>((resolve, reject) => {
    answer = resolve;
    refuse = reject;
  });
  return { promise, answer, refuse };
}

/** What the screens listen with while Rust matches. */
function listenerOf(args: unknown) {
  const { progress } = args as {
    progress: { onmessage: (progress: MatchProgress) => void };
  };
  return (step: MatchProgress) => act(() => progress.onmessage(step));
}

test('a word that comes after the end does not start the matching again', async () => {
  const run = later<MatchProgress>();
  let report = (_step: MatchProgress) => {};
  let loads = 0;
  rustAnswers({
    library: () => {
      loads += 1;
      return LIBRARY();
    },
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: (args) => {
      report = listenerOf(args);
      return run.promise;
    },
  });
  openApp();
  await screen.findByText('1 movie and 0 series');
  await waitFor(() => {
    report({ done: 1, total: 2 });
    expect(screen.getByText('Getting names and pictures: 1 of 2')).toBeVisible();
  });

  run.answer({ done: 2, total: 2 });
  await waitFor(() => expect(loads).toBe(2));
  await waitFor(() => expect(screen.queryByText(/^Getting names/)).toBeNull());
  report({ done: 2, total: 2 });

  expect(screen.queryByText(/^Getting names/)).toBeNull();
});

test('removing the key also removes the problem of a match that just ended', async () => {
  const lastLoad = later<unknown>();
  const run = later<MatchProgress>();
  let loads = 0;
  rustAnswers({
    library: () => {
      loads += 1;
      return loads === 2 ? lastLoad.promise : LIBRARY();
    },
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => run.promise,
    forget_tmdb_key: () => {},
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const key = await names();
  await user.click(await key.findByRole('button', { name: 'Remove key' }));
  await screen.findByText(/^Nothing new/);

  run.refuse({ kind: 'tmdbUnreachable' });
  await waitFor(() => expect(loads).toBe(2));
  await user.click(key.getByRole('button', { name: 'Remove it' }));
  expect(await key.findByLabelText('Your TMDB key')).toBeVisible();
  await act(async () => lastLoad.answer(LIBRARY()));

  expect(key.queryByText(/^TMDB can not be reached/)).toBeNull();
});

test('a key that is gone from the password store is asked for again', async () => {
  rustAnswers({
    library: LIBRARY,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => {
      throw { kind: 'noKey' };
    },
  });
  openApp('#/settings');
  const key = await names();

  expect(await key.findByLabelText('Your TMDB key')).toBeVisible();
  expect(key.queryByText('Add your TMDB key in Settings first.')).toBeNull();
});

test('a saved key clears the problem before it, even without a library', async () => {
  rustAnswers({
    has_tmdb_key: () => {
      throw { kind: 'keyStoreUnusable', details: 'locked' };
    },
    save_tmdb_key: () => {},
  });
  const user = userEvent.setup();
  openApp('#/settings');
  const key = await names();
  expect(await key.findByText(/could not use the password store/)).toBeVisible();

  await user.type(key.getByLabelText('Your TMDB key'), 'made-up-key{Enter}');

  expect(await key.findByText(/^Your key is saved/)).toBeVisible();
  expect(key.queryByText(/could not use the password store/)).toBeNull();
});

test('an answer shows as soon as it is saved, also while newer names are loaded', async () => {
  const run = later<MatchProgress>();
  const newest = later<unknown>();
  let loads = 0;
  let isKept = false;
  const afterKeeping = later<void>();
  rustAnswers({
    library: () => {
      loads += 1;
      const now = madeUpLibrary({
        movies: [
          { movie: movie('Loose Ends', null, { state: isKept ? 'kept' : 'notFound' }) },
        ],
      });
      if (loads === 2) {
        return afterKeeping.promise.then(() => now);
      }
      return loads === 3 ? newest.promise : now;
    },
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    search_titles: () => [],
    match_titles: () => run.promise,
    keep_name: () => {
      isKept = true;
    },
  });
  const user = userEvent.setup();
  openApp('#/movies/match/looseends');

  const keep = await screen.findByRole('button', { name: 'Keep the name of my file' });
  await waitFor(() => expect(keep).toBeEnabled());
  await user.click(keep);
  await waitFor(() => expect(loads).toBe(2));
  run.answer({ done: 1, total: 1 });
  await waitFor(() => expect(loads).toBe(3));
  await act(async () => afterKeeping.answer());

  expect(screen.getByRole('status')).toHaveTextContent('You kept the name of your file.');
});

test('a picked title gets its pictures and episodes without a new scan', async () => {
  let isPicked = false;
  let matches = 0;
  rustAnswers({
    library: () =>
      madeUpLibrary({
        movies: [
          {
            movie: movie('Loose Ends', null, { state: isPicked ? 'picked' : 'notFound' }),
          },
        ],
      }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    search_titles: () => [
      { id: 7, title: 'Loose Ends', year: 1999, overview: null, poster: null },
    ],
    match_titles: () => {
      matches += 1;
      return { done: 0, total: 0 };
    },
    pick_title: () => {
      isPicked = true;
    },
  });
  const user = userEvent.setup();
  openApp('#/movies/match/looseends');
  await waitFor(() => expect(matches).toBe(1));

  await user.click(await screen.findByRole('button', { name: /^Loose Ends/ }));

  await waitFor(() => expect(matches).toBe(2));
});
