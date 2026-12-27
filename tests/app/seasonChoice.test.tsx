import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Series, Watch } from '@/shared/bridge/library';
import {
  episode,
  madeUpLibrary,
  NOTHING_NEW,
  rustAnswers,
  season,
  series,
  UNTOUCHED,
} from '../setup/rust';
import { openApp } from './openApp';

const WATCHED: Watch = { ...UNTOUCHED, watched: true, changedAt: 100 };
const TIDE = series(
  'Tide',
  null,
  [
    season(0, [1]),
    {
      number: 1,
      zips: 0,
      episodes: [episode(1, { watch: WATCHED }), episode(2, { last: 3, watch: WATCHED })],
    },
    season(2, [1, 2]),
    season(3, [], 2),
    season(12, [1]),
  ],
  { next: { season: 2, episode: 1 } },
);

async function open(show: Series = TIDE) {
  rustAnswers({
    library: () => madeUpLibrary({ series: [show] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/series/title/tide');
  await screen.findByRole('heading', { level: 1, name: 'Tide' });
  return userEvent.setup();
}

const button = () => screen.getByRole('combobox', { name: 'Seasons' });
const list = () => screen.queryByRole('listbox', { name: 'Seasons' });
const options = () =>
  within(screen.getByRole('listbox')).getAllByRole('option') as HTMLElement[];
/** The option that the keyboard is on, as a screen reader hears it. */
const current = () =>
  document.getElementById(button().getAttribute('aria-activedescendant') ?? '')
    ?.textContent;
const isOpen = (name: string) => screen.queryByRole('region', { name }) !== null;

test('the list has every season with its episodes, and the specials last', async () => {
  const user = await open();
  expect(button()).toHaveTextContent('Season 2');
  expect(button()).toHaveAttribute('aria-expanded', 'false');
  expect(list()).toBeNull();

  await user.click(button());

  expect(button()).toHaveAttribute('aria-expanded', 'true');
  expect(options().map((option) => option.textContent)).toEqual([
    // A file with two episodes counts as two.
    'Season 1, 3 episodes, watched',
    'Season 2, 2 episodes',
    'Season 3, still zipped',
    'Season 12, 1 episode',
    'Specials, 1 episode',
  ]);
  expect(options().map((option) => option.getAttribute('aria-selected'))).toEqual([
    ...['false', 'true', 'false', 'false', 'false'],
  ]);
});

test('pressing a season opens it and closes the list', async () => {
  const user = await open();
  await user.click(button());

  await user.click(screen.getByRole('option', { name: /^Season 1,/ }));

  expect(isOpen('Season 1')).toBe(true);
  expect(isOpen('Season 2')).toBe(false);
  expect(list()).toBeNull();
  expect(button()).toHaveTextContent('Season 1');
  expect(button()).toHaveFocus();
});

test('the button closes the list again, and so does a press beside it', async () => {
  const user = await open();
  await user.click(button());
  await user.click(button());
  expect(list()).toBeNull();

  await user.click(button());
  await user.click(screen.getByRole('heading', { level: 1 }));
  expect(list()).toBeNull();
  expect(isOpen('Season 2')).toBe(true);
});

test('the arrows, Home and End go through the list, and Enter chooses', async () => {
  const user = await open();
  button().focus();

  await user.keyboard('{ArrowDown}');
  expect(current()).toMatch(/^Season 2,/);
  await user.keyboard('{ArrowDown}');
  expect(current()).toMatch(/^Season 3,/);
  await user.keyboard('{Home}');
  expect(current()).toMatch(/^Season 1,/);
  await user.keyboard('{ArrowUp}');
  expect(current()).toMatch(/^Season 1,/);
  await user.keyboard('{End}');
  expect(current()).toMatch(/^Specials,/);
  await user.keyboard('{ArrowDown}');
  expect(current()).toMatch(/^Specials,/);
  // Nothing is chosen until the viewer says so.
  expect(isOpen('Season 2')).toBe(true);
  await user.keyboard('{Enter}');

  expect(list()).toBeNull();
  expect(isOpen('Specials')).toBe(true);
  expect(button()).toHaveFocus();
});

test.each(['{Enter}', ' ', '{ArrowUp}'])('"%s" opens the list', async (key) => {
  const user = await open();
  button().focus();

  await user.keyboard(key);

  expect(current()).toMatch(/^Season 2,/);
});

test('Escape closes the list and changes nothing', async () => {
  const user = await open();
  await user.click(button());
  await user.keyboard('{Home}{Escape}');

  expect(list()).toBeNull();
  expect(isOpen('Season 2')).toBe(true);
  expect(button()).toHaveFocus();
});

test('Tab chooses the season and goes on to the first episode', async () => {
  const user = await open();
  await user.click(button());

  await user.keyboard('{Home}');
  await user.tab();

  expect(list()).toBeNull();
  expect(isOpen('Season 1')).toBe(true);
});

test.each([
  ['sp', 'Specials'],
  ['3', 'Season 3'],
  ['12', 'Season 12'],
  ['season 1', 'Season 1'],
  // The same letter again goes on to the next one, and starts over after the last.
  ['ss', 'Season 12'],
])('typing "%s" goes to %s', async (letters, name) => {
  const user = await open();
  button().focus();

  await user.keyboard(letters);

  expect(current()).toMatch(new RegExp(`^${name},`));
  await user.keyboard('{Enter}');
  expect(isOpen(name)).toBe(true);
});

test('with one season there is its name, and nothing to choose', async () => {
  await open(series('Tide', null, [season(1, [1, 2])]));

  expect(screen.getByRole('heading', { level: 2, name: 'Season 1' })).toBeVisible();
  expect(screen.queryByRole('combobox')).toBeNull();
});
