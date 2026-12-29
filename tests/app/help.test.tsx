import { screen, waitFor, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Library, Title } from '@/shared/bridge/library';
import {
  madeUpLibrary,
  movie,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
} from '../setup/rust';
import { openApp } from './openApp';

const UNSURE = movie('Loose Ends', null, { state: 'unsure' });
const LOST = series('Home Tapes', null, [season(1, [1])], { state: 'notFound' });

/** An app with a key, whose library is given by `library` each time it is asked. */
function answersOf(library: () => Library) {
  return {
    library,
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => ({ done: 0, total: 0 }),
  };
}

test('Home leads to the titles that need help, and to the files too', async () => {
  rustAnswers({
    ...answersOf(() =>
      madeUpLibrary({
        movies: [
          { movie: movie('Paper Boats', 2011, { state: 'sure' }) },
          { movie: UNSURE },
        ],
        series: [LOST],
        unclear: [{ path: 'Tide/finale.mkv', reason: 'noEpisode' }],
      }),
    ),
    check_library: () => ({ ...NOTHING_NEW, unreadable: ['D:\\Media\\Films\\Locked'] }),
  });
  const user = userEvent.setup();
  openApp();

  await user.click(await screen.findByRole('link', { name: '4 things need your help' }));

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'Needs your help',
  );
  const titles = screen.getByRole('region', { name: '2 titles' });
  expect(
    within(titles)
      .getAllByRole('link')
      .map((link) => link.textContent),
  ).toEqual([
    'Loose EndsMovieForgaya is not sure which title on TMDB this is.',
    'Home TapesSeriesTMDB has nothing with this name.',
  ]);
  const files = screen.getByRole('region', { name: '1 file' });
  expect(files).toHaveTextContent('Tide/finale.mkv');
  expect(files).toHaveTextContent('Its name has no episode number.');
  expect(
    screen.getByRole('region', { name: '1 place could not be read' }),
  ).toHaveTextContent('D:\\Media\\Films\\Locked');
});

test('when nothing needs help, it says so', async () => {
  rustAnswers(answersOf(() => madeUpLibrary()));
  openApp('#/settings/help');

  expect(await screen.findByText('Nothing needs your help')).toBeVisible();
});

test('an unsure title is searched at once, and picking one answers it', async () => {
  let picked: Title | undefined;
  const asked = rustAnswers({
    ...answersOf(() =>
      madeUpLibrary({ movies: [{ movie: { ...UNSURE, ...picked } }], series: [LOST] }),
    ),
    search_titles: () => [
      { id: 8, title: 'Loose Ends', year: 2001, poster: null },
      { id: 9, title: 'Loose Ends', year: 2014, poster: 'C:\\data\\posters\\9.jpg' },
    ],
    pick_title: () => {
      picked = { ...UNSURE, state: 'picked', year: 2014 };
    },
  });
  const user = userEvent.setup();
  openApp('#/settings/help');

  await user.click(await screen.findByRole('link', { name: /^Loose Ends/ }));
  const results = await screen.findByRole('list', { name: 'Titles on TMDB' });
  expect(asked).toContainEqual({
    command: 'search_titles',
    args: { kind: 'movie', text: 'Loose Ends' },
  });
  await user.click(within(results).getByRole('button', { name: 'Loose Ends 2014' }));

  expect(await screen.findByRole('status')).toHaveTextContent('You picked this title.');
  expect(asked).toContainEqual({
    command: 'pick_title',
    args: { title: UNSURE.key, id: 9 },
  });
  expect(
    screen.getByRole('link', { name: '1 more thing needs your help' }),
  ).toBeVisible();
});

test('a wrong match can be changed from its card, with other words', async () => {
  const wrong = movie('Paper Boats Forever', 2019, {
    state: 'sure',
    fileTitle: 'Paper Boats',
  });
  const asked = rustAnswers({
    ...answersOf(() => madeUpLibrary({ movies: [{ movie: wrong }] })),
    search_titles: () => [],
  });
  const user = userEvent.setup();
  openApp('#/movies');

  await user.click(await screen.findByRole('link', { name: 'Paper Boats Forever 2019' }));
  await user.click(await screen.findByRole('link', { name: 'Wrong title?' }));
  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent(
    'Paper Boats Forever',
  );
  expect(screen.getByText('Paper Boats', { selector: 'dd' })).toBeVisible();
  expect(asked.some(({ command }) => command === 'search_titles')).toBe(false);

  const box = screen.getByRole('searchbox', { name: 'Search TMDB' });
  await user.clear(box);
  await user.type(box, 'Paper Boats 2011{Enter}');

  expect(await screen.findByText(/^TMDB has nothing for these words/)).toBeVisible();
  expect(asked).toContainEqual({
    command: 'search_titles',
    args: { kind: 'movie', text: 'Paper Boats 2011' },
  });
});

test('the name of the file can stay', async () => {
  let isKept = false;
  const asked = rustAnswers({
    ...answersOf(() =>
      madeUpLibrary({ series: [{ ...LOST, state: isKept ? 'kept' : 'notFound' }] }),
    ),
    search_titles: () => [],
    keep_name: () => {
      isKept = true;
    },
  });
  const user = userEvent.setup();
  openApp('#/series');

  await user.click(await screen.findByRole('link', { name: 'Home Tapes' }));
  await user.click(await screen.findByRole('link', { name: 'Needs your help' }));
  await user.click(
    await screen.findByRole('button', { name: 'Keep the name of my file' }),
  );

  expect(await screen.findByRole('status')).toHaveTextContent(
    'You kept the name of your file.',
  );
  expect(asked).toContainEqual({ command: 'keep_name', args: { title: LOST.key } });
});

test('a search without the internet says so, and can be tried again', async () => {
  let isOnline = false;
  rustAnswers({
    ...answersOf(() => madeUpLibrary({ movies: [{ movie: UNSURE }] })),
    search_titles: () => {
      if (!isOnline) {
        throw { kind: 'tmdbUnreachable' };
      }
      return [{ id: 8, title: 'Loose Ends', year: 2001, poster: null }];
    },
  });
  const user = userEvent.setup();
  openApp('#/movies/match/looseends');

  expect(await screen.findByRole('alert')).toHaveTextContent('TMDB can not be reached.');
  isOnline = true;
  await user.click(screen.getByRole('button', { name: 'Search' }));

  expect(await screen.findByRole('button', { name: 'Loose Ends 2001' })).toBeVisible();
  expect(screen.queryByRole('alert')).not.toBeInTheDocument();
});

test('without a key, a title leads to the place to add one', async () => {
  const asked = rustAnswers({
    library: () => madeUpLibrary({ movies: [{ movie: movie('Paper Boats', 2011) }] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/movies/match/paperboats?year=2011');

  expect(await screen.findByRole('link', { name: 'Add your TMDB key' })).toBeVisible();
  expect(
    screen.queryByRole('searchbox', { name: 'Search TMDB' }),
  ).not.toBeInTheDocument();
  await waitFor(() => expect(asked.at(-1)?.command).not.toBe('search_titles'));
});

test('a title that is gone after a scan leads back to its shelf', async () => {
  rustAnswers(answersOf(() => madeUpLibrary({ movies: [{ movie: UNSURE }] })));
  openApp('#/movies/match/gone');

  expect(await screen.findByRole('heading', { level: 1 })).toHaveTextContent('Movies');
});

test('picking the title that another file already has leads to the two as one', async () => {
  const files = (path: string) => ({ versions: [{ path, size: 1 }] });
  const known = movie('Paper Boats', 2011, { state: 'sure', ...files('Boats.mkv') });
  const strange = movie('pb final cut', null, { state: 'unsure', ...files('pb.mkv') });
  let shelf = [{ movie: known }, { movie: strange }];
  rustAnswers({
    library: () => madeUpLibrary({ movies: shelf }),
    check_library: () => NOTHING_NEW,
    has_tmdb_key: () => true,
    match_titles: () => ({ done: 0, total: 0 }),
    search_titles: () => [{ id: 7, title: 'Paper Boats', year: 2011, poster: null }],
    pick_title: () => {
      const versions = [...known.versions, ...strange.versions];
      shelf = [{ movie: { ...known, versions } }];
    },
  });
  openApp('#/movies/match/pbfinalcut');
  const user = userEvent.setup();

  await user.click(await screen.findByRole('button', { name: 'Paper Boats 2011' }));

  expect(await screen.findByRole('link', { name: 'Back to Paper Boats' })).toBeVisible();
  expect(screen.getByText('Forgaya found this title by its name.')).toBeVisible();
});
