import { act, screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { MatchState, Movie } from '@/shared/bridge/library';
import type { FoundTitle } from '@/shared/bridge/titles';
import { noticeMark } from '../setup/noticeMark';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

const PAGE = '#/movies/match/looseends';
const FOUND: FoundTitle = { id: 8, title: 'Loose Ends', year: 2001, poster: null };

const looseEnds = (state: MatchState) => movie('Loose Ends', null, { state });

/** An app with a key, whose only movie is given by `current` each time. */
function answersOf(current: () => Movie) {
  return {
    library: () => madeUpLibrary({ movies: [{ movie: current() }] }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: (): unknown => ({ done: 0, total: 0 }),
  };
}

test('a search that fails does not say that TMDB has nothing', async () => {
  let isOnline = true;
  rustAnswers({
    ...answersOf(() => looseEnds('notFound')),
    search_titles: () => {
      if (!isOnline) {
        throw { kind: 'tmdbUnreachable' };
      }
      return [];
    },
  });
  const user = userEvent.setup();
  openApp(PAGE);
  expect(await screen.findByText(/^TMDB has nothing for these words/)).toBeVisible();

  isOnline = false;
  await user.click(screen.getByRole('button', { name: 'Search' }));

  expect(await screen.findByRole('alert')).toHaveTextContent('TMDB can not be reached.');
  expect(noticeMark(screen.getByRole('alert'))).toBe('danger');
  expect(screen.queryByText(/^TMDB has nothing for these words/)).toBeNull();
});

test('keeping the name does not look like a search', async () => {
  rustAnswers({
    ...answersOf(() => looseEnds('sure')),
    keep_name: () => new Promise(() => {}),
  });
  const user = userEvent.setup();
  openApp(PAGE);
  const keep = await screen.findByRole('button', { name: 'Keep the name of my file' });

  await user.click(keep);

  expect(keep).toBeDisabled();
  expect(screen.queryByText('Searching…')).toBeNull();
});

test('a title that turns out unsure while its page is open gets its answers', async () => {
  let state: MatchState = 'waiting';
  let finish = () => {};
  rustAnswers({
    ...answersOf(() => looseEnds(state)),
    match_titles: () =>
      new Promise((resolve) => {
        finish = () => {
          state = 'unsure';
          resolve({ done: 1, total: 1 });
        };
      }),
    search_titles: () => [FOUND],
  });
  openApp(PAGE);
  expect(await screen.findByText(/^TMDB was not asked/)).toBeVisible();
  expect(screen.queryByRole('list', { name: 'Titles on TMDB' })).toBeNull();

  await waitFor(() => {
    finish();
    expect(screen.getByRole('status')).toHaveTextContent('Pick the right one below.');
  });

  expect(await screen.findByRole('button', { name: 'Loose Ends 2001' })).toBeVisible();
});

test.each<MatchState>(['sure', 'picked', 'unsure', 'notFound'])(
  'without a key, a title that was %s only says what a key brings',
  async (state) => {
    rustAnswers({
      ...answersOf(() => looseEnds(state)),
      has_tmdb_key: () => false,
    });
    openApp(PAGE);

    expect(await screen.findByRole('status')).toHaveTextContent(
      'Add a key from TMDB, and your titles get their real names and posters.',
    );
    expect(screen.getByRole('link', { name: 'Add your TMDB key' })).toBeVisible();
  },
);

test('one title that only looks alike is not called more than one', async () => {
  rustAnswers({ ...answersOf(() => looseEnds('unsure')), search_titles: () => [FOUND] });
  openApp(PAGE);

  const results = await screen.findByRole('list', { name: 'Titles on TMDB' });
  expect(within(results).getAllByRole('button')).toHaveLength(1);
  expect(screen.getByRole('status')).toHaveTextContent(
    'Forgaya is not sure which title on TMDB this is. Pick the right one below.',
  );
});

test.each([
  ['picking a title', 'Loose Ends 2001', 'You picked this title.'],
  ['keeping the name', 'Keep the name of my file', 'You kept the name of your file.'],
])('after %s, the keyboard goes on from the answer', async (_, press, says) => {
  let state: MatchState = 'unsure';
  rustAnswers({
    ...answersOf(() => looseEnds(state)),
    search_titles: () => [FOUND],
    pick_title: () => {
      state = 'picked';
    },
    keep_name: () => {
      state = 'kept';
    },
  });
  const user = userEvent.setup();
  openApp(PAGE);
  await screen.findByRole('list', { name: 'Titles on TMDB' });

  act(() => screen.getByRole('button', { name: press }).focus());
  await user.keyboard('{Enter}');

  const answer = await screen.findByText(says);
  await waitFor(() => expect(answer).toHaveFocus());
});

test('a title that needs help leads back to the page for help', async () => {
  rustAnswers({ ...answersOf(() => looseEnds('unsure')), search_titles: () => [FOUND] });
  const user = userEvent.setup();
  openApp(PAGE);

  await user.click(await screen.findByRole('link', { name: 'Needs your help' }));

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'Needs your help',
  );
});

test('once a title is put right, the way back leads to its own page', async () => {
  let state: MatchState = 'unsure';
  rustAnswers({
    ...answersOf(() => looseEnds(state)),
    search_titles: () => [FOUND],
    pick_title: () => {
      state = 'picked';
    },
  });
  const user = userEvent.setup();
  openApp(PAGE);
  await user.click(await screen.findByRole('button', { name: 'Loose Ends 2001' }));

  await user.click(await screen.findByRole('link', { name: 'Back to Loose Ends' }));

  expect(await screen.findByRole('button', { name: 'Play' })).toBeVisible();
  expect(screen.queryByText('Name in your files')).not.toBeInTheDocument();
});
