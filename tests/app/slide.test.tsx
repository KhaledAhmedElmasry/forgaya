import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import { slideBetween } from '@/app/slide';
import { madeUpLibrary, movie, NOTHING_NEW, rustAnswers } from '../setup/rust';
import { openApp } from './openApp';

test.each([
  ['/', '/movies', 'forward'],
  ['/movies', '/series', 'forward'],
  ['/series', '/settings', 'forward'],
  ['/settings', '/movies', 'back'],
  ['/movies', '/', 'back'],
  ['/movies', '/movies/title/ferry', 'forward'],
  ['/movies/title/ferry', '/movies', 'back'],
  ['/', '/series/title/lantern', 'forward'],
  ['/series/title/lantern', '/', 'back'],
  ['/settings', '/settings/licenses', 'forward'],
  ['/settings', '/folders', 'forward'],
  ['/folders', '/settings', 'back'],
  ['/movies/title/ferry', '/movies/match/ferry', 'forward'],
  ['/search', '/movies/title/ferry', 'forward'],
  ['/movies/title/ferry', '/search', 'back'],
])('from %s to %s the page slides %s', (from, to, slide) => {
  expect(slideBetween(from, to)).toBe(slide);
});

test.each([
  ['/', '/search'],
  ['/series', '/search'],
  ['/search', '/movies'],
])('nothing slides while the viewer types: %s to %s', (from, to) => {
  expect(slideBetween(from, to)).toBe('still');
});

test('a page slides in from the side of its place in the sidebar', async () => {
  rustAnswers({
    library: () => madeUpLibrary({ movies: [{ movie: movie('The Long Ferry', 2019) }] }),
    check_library: () => NOTHING_NEW,
  });
  const user = userEvent.setup();
  openApp();
  const page = () => screen.getByRole('main');
  const press = (name: string) =>
    user.click(within(screen.getByRole('navigation')).getByRole('link', { name }));

  expect(page()).toHaveAttribute('data-slide', 'still');
  await press('Series');
  expect(page()).toHaveAttribute('data-slide', 'forward');
  await press('Movies');
  expect(page()).toHaveAttribute('data-slide', 'back');
  await user.click(await screen.findByRole('link', { name: 'The Long Ferry 2019' }));
  expect(page()).toHaveAttribute('data-slide', 'forward');
});
