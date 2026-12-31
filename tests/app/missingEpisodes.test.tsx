import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { MissingSeason, Season } from '@/shared/bridge/library';
import { madeUpLibrary, NOTHING_NEW, rustAnswers, season, series } from '../setup/rust';
import { openApp } from './openApp';

const missing = (
  number: number,
  isWhole: boolean,
  episodes: [number, string | null][],
): MissingSeason => ({
  number,
  isWhole,
  episodes: episodes.map(([number, title]) => ({ number, title })),
});

const WHOLE = missing(2, true, [
  [1, 'Low Water'],
  [2, null],
]);
const SOME = missing(1, false, [
  [2, 'The Storm'],
  [4, null],
]);

async function open(seasons: Season[], missing: MissingSeason[]) {
  const tide = series('Tide', 2019, seasons, {
    missing,
    next: { season: seasons[0]?.number ?? 1, episode: 1 },
  });
  rustAnswers({
    library: () => madeUpLibrary({ series: [tide] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/series/title/tide?year=2019');
  await screen.findByRole('heading', { level: 1, name: 'Tide' });
}

const rows = (name: string) =>
  within(screen.getByRole('region', { name }))
    .getAllByRole('listitem')
    .map((row) => row.textContent);

test('the episodes that are missing stand between the others', async () => {
  await open([season(1, [1, 3])], [SOME]);

  const [first, second, third, fourth] = rows('Season 1');
  expect(first).toContain('Episode 1');
  expect(second).toBe('2. The StormYou don’t have it');
  expect(third).toContain('Episode 3');
  expect(fourth).toBe('Episode 4You don’t have it');
});

test('a missing episode can not be played or marked', async () => {
  await open([season(1, [1, 3])], [SOME]);

  const row = screen.getByText('The Storm').closest('li');
  expect(within(row as HTMLElement).queryByRole('button')).toBeNull();
});

test('a season that is missing is in the list of seasons, and says so', async () => {
  await open([season(1, [1, 3]), season(3, [1])], [SOME, WHOLE]);
  const user = userEvent.setup();

  await user.click(screen.getByRole('combobox', { name: 'Seasons' }));
  expect(screen.getAllByRole('option').map((option) => option.textContent)).toEqual([
    'Season 1, 2 episodes, 2 missing',
    'Season 2, you don’t have it',
    'Season 3, 1 episode',
  ]);

  await user.click(screen.getByRole('option', { name: /Season 2/ }));
  const part = screen.getByRole('region', { name: 'Season 2' });
  expect(part).toHaveTextContent('You don’t have this season.');
  expect(rows('Season 2')).toEqual([
    '1. Low WaterYou don’t have it',
    'Episode 2You don’t have it',
  ]);
});

test('the page opens on a season that is there', async () => {
  await open([season(3, [1])], [missing(1, true, [[1, null]]), WHOLE]);

  expect(screen.getByRole('region', { name: 'Season 3' })).toBeVisible();
});

test.each([
  [[], '2019, 1 season, 0 of 2 watched'],
  [[SOME], '2019, 1 season, 0 of 2 watched, 2 episodes missing'],
  [[WHOLE], '2019, 1 season, 0 of 2 watched, 1 season missing'],
  [[SOME, WHOLE], '2019, 1 season, 0 of 2 watched, 1 season and 2 episodes missing'],
])('the page counts what is missing: %#', async (missing, words) => {
  await open([season(1, [1, 3])], missing);

  expect(screen.getByText(words)).toBeVisible();
});

test.each([
  [[], '2019'],
  [[SOME], '2019, 2 episodes missing'],
  [[SOME, WHOLE], '2019, 1 season missing'],
])('the card of a series says that something is missing: %#', async (missing, words) => {
  rustAnswers({
    library: () =>
      madeUpLibrary({ series: [series('Tide', 2019, [season(1, [1])], { missing })] }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/series');

  const card = await screen.findByRole('link', { name: /Tide/ });
  expect(within(card).getByText(words)).toBeVisible();
});
