import { screen, within } from '@testing-library/react';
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
} from '../setup/rust';
import { openApp } from './openApp';

const LIBRARY: Partial<Library> = {
  movies: [
    { movie: movie('Café Ämber', 1999) },
    { movie: movie('The Long Ferry', 2019, { fileTitle: 'long.boat' }) },
    set('Lantern', [movie('Lantern', 2001), movie('Lantern II', 2004)]),
    { movie: movie('مدينة الأحلام', 1980) },
    { movie: movie('A Slow Lantern', 1970) },
    { movie: movie('$', 1971) },
  ],
  series: [series('Lantern Street', 2013, [season(1, [1])])],
};

async function openSearch(parts = LIBRARY) {
  rustAnswers({
    library: () => madeUpLibrary(parts),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/search');
  return {
    user: userEvent.setup(),
    box: await screen.findByRole('searchbox', {
      name: 'Name of a movie, a set or a series',
    }),
  };
}

const found = (kind = 'Movies') =>
  within(screen.getByRole('region', { name: kind }))
    .getAllByRole('link')
    .map((card) => card.getAttribute('aria-label'));

test('the page is ready to type on, and says what to type', async () => {
  const { box } = await openSearch();

  expect(box).toHaveFocus();
  expect(screen.getByText('Find a title by its name')).toBeVisible();
});

test('movies, sets and series are found while typing, the closest first', async () => {
  const { user, box } = await openSearch();

  await user.type(box, 'lant');

  expect(found()).toEqual([
    'Lantern 2 movies',
    'Lantern 2001',
    'Lantern II 2004',
    'A Slow Lantern 1970',
  ]);
  expect(found('Series')).toEqual(['Lantern Street 2013']);
  expect(screen.getByRole('status')).toHaveTextContent('5 titles');
});

test.each([
  ['accents and big letters', 'CAFE amber', 'Café Ämber 1999'],
  ['words in any order', 'ferry long', 'The Long Ferry 2019'],
  ['the name in the files', 'long boat', 'The Long Ferry 2019'],
  ['Arabic letters', 'الاحلام', 'مدينة الأحلام 1980'],
  ['a name of signs alone', '$', '$ 1971'],
])('%s do not matter, or are found', async (_, typed, card) => {
  const { user, box } = await openSearch();

  await user.type(box, typed);

  expect(found()).toEqual([card]);
});

test('when nothing has the name, it says so', async () => {
  const { user, box } = await openSearch();

  await user.type(box, 'zebra');

  expect(screen.getByRole('status')).toHaveTextContent('Nothing has this name');
  expect(screen.queryByRole('region')).not.toBeInTheDocument();
});

test('what was typed is still there after going back', async () => {
  const { user, box } = await openSearch();
  await user.type(box, 'lantern');

  await user.click(screen.getByRole('link', { name: 'Lantern II 2004' }));
  await user.click(await screen.findByRole('link', { name: 'Back to search' }));

  const again = await screen.findByRole('searchbox');
  expect(again).toHaveValue('lantern');
  expect(found()).toContain('Lantern II 2004');
});

test('a search opened from the sidebar starts empty', async () => {
  const { user, box } = await openSearch();
  await user.type(box, 'lantern');

  await user.click(screen.getByRole('link', { name: 'Settings' }));
  await user.click(screen.getByRole('link', { name: 'Search' }));

  expect(await screen.findByRole('searchbox')).toHaveValue('');
  expect(screen.getByRole('searchbox')).toHaveFocus();
});

test('a word that is in very many names shows the first of them', async () => {
  const movies = Array.from({ length: 2000 }, (_, index) => ({
    movie: movie(`Reel ${index}`, null),
  }));
  const { user, box } = await openSearch({
    movies,
    series: [series('Reel Street', null, [season(1, [1])])],
  });

  await user.type(box, 'reel');

  expect(found()).toHaveLength(60);
  expect(found('Series')).toEqual(['Reel Street']);
  expect(
    screen.getByText('And 1940 more. Type more of the name to find them.'),
  ).toBeVisible();
  expect(screen.getByRole('status')).toHaveTextContent('2001 titles');
});
