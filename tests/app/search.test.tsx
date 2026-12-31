import { screen, waitFor, within } from '@testing-library/react';
import userEvent, { type UserEvent } from '@testing-library/user-event';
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

async function openSearch(parts = LIBRARY, address = '#/') {
  rustAnswers({
    library: () => madeUpLibrary(parts),
    check_library: () => NOTHING_NEW,
  });
  openApp(address);
  return { user: userEvent.setup(), box: await findBox() };
}

const findBox = () =>
  screen.findByRole('searchbox', { name: 'Search your movies and series' });
const title = () => screen.getByRole('heading', { level: 1 });
const inSidebar = (name: string) =>
  within(screen.getByRole('navigation', { name: 'Main' })).getByRole('link', { name });

const found = (kind = 'Movies') =>
  within(screen.getByRole('region', { name: kind }))
    .getAllByRole('link')
    .map((card) => card.getAttribute('aria-label'));

test.each(['#/', '#/movies', '#/series'])(
  'the bar is on every page to look through, and the first letter opens the search: %s',
  async (address) => {
    const { user, box } = await openSearch(LIBRARY, address);

    await user.type(box, 'ferry');

    expect(title()).toHaveTextContent('Search');
    expect(found()).toEqual(['The Long Ferry 2019']);
    expect(box).toHaveValue('ferry');
    expect(box).toHaveFocus();
  },
);

test.each([
  '#/settings',
  '#/settings/help',
  '#/settings/licenses',
  '#/folders',
  '#/series/title/lanternstreet?year=2013',
  '#/series/match/lanternstreet?year=2013',
])('there is no bar where nothing is looked through: %s', async (address) => {
  rustAnswers({
    library: () => madeUpLibrary(LIBRARY),
    check_library: () => NOTHING_NEW,
  });
  openApp(address);

  expect(await screen.findByRole('heading', { level: 1 })).toBeVisible();
  expect(window.location.hash).toBe(address);
  expect(screen.queryByRole('searchbox')).toBeNull();
});

test('without titles there is no bar', async () => {
  rustAnswers({ library: () => madeUpLibrary(), check_library: () => NOTHING_NEW });
  openApp('#/movies');

  expect(await screen.findByText('No movies yet')).toBeVisible();
  expect(screen.queryByRole('searchbox')).toBeNull();
});

test.each([
  [
    'the cross',
    (user: UserEvent) =>
      user.click(screen.getByRole('button', { name: 'Clear the search' })),
  ],
  ['Escape', (user: UserEvent) => user.keyboard('{Escape}')],
  ['taking the letters away', (user: UserEvent) => user.keyboard('{Backspace>3}')],
])('%s leads back to the page before the search', async (_, clear) => {
  const { user, box } = await openSearch(LIBRARY, '#/movies');
  await user.type(box, 'fer');
  expect(title()).toHaveTextContent('Search');

  await clear(user);

  expect(title()).toHaveTextContent('Movies');
  expect(box).toHaveValue('');
  expect(box).toHaveFocus();
  expect(screen.queryByRole('button', { name: 'Clear the search' })).toBeNull();
});

test('Escape in an empty bar stays on the page', async () => {
  const { user, box } = await openSearch(LIBRARY, '#/movies');

  await user.click(box);
  await user.keyboard('{Escape} ');

  expect(title()).toHaveTextContent('Movies');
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

  await user.type(box, 'zebra <&>');

  expect(screen.getByRole('status')).toHaveTextContent(
    'None of your titles has “zebra <&>” in its name.',
  );
  expect(screen.queryByRole('region')).not.toBeInTheDocument();
});

test('what was typed is still there after going back', async () => {
  const { user, box } = await openSearch();
  await user.type(box, 'lantern');

  await user.click(screen.getByRole('link', { name: 'Lantern II 2004' }));
  await user.click(await screen.findByRole('link', { name: 'Back to search' }));

  expect(await findBox()).toHaveValue('lantern');
  expect(found()).toContain('Lantern II 2004');
});

test('another page has an empty bar, and its search starts anew', async () => {
  const { user, box } = await openSearch();
  await user.type(box, 'lantern');

  await user.click(inSidebar('Series'));
  expect(title()).toHaveTextContent('Series');
  expect(box).toHaveValue('');

  await user.type(box, 'ferry');
  expect(found()).toEqual(['The Long Ferry 2019']);
  await user.keyboard('{Escape}');
  expect(title()).toHaveTextContent('Series');
});

test('the bar is empty again after a page without one', async () => {
  const { user, box } = await openSearch();
  await user.type(box, 'lantern');

  await user.click(inSidebar('Settings'));
  expect(screen.queryByRole('searchbox')).toBeNull();
  await user.click(inSidebar('Movies'));

  expect(await findBox()).toHaveValue('');
});

test('other letters start at the top of what they find', async () => {
  const { user, box } = await openSearch();
  await user.type(box, 'lan');
  screen.getByRole('main').scrollTop = 500;

  await user.type(box, 't');

  await waitFor(() => expect(screen.getByRole('main').scrollTop).toBe(0));
});

test('the address of the search without letters leads to Home', async () => {
  await openSearch(LIBRARY, '#/search');

  expect(inSidebar('Home')).toHaveAttribute('aria-current', 'page');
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
