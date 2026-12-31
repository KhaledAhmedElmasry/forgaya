import { screen, within } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test } from 'vitest';
import type { Universe } from '@/shared/bridge/library';
import { madeUpLibrary, NOTHING_NEW, rustAnswers, season, series } from '../setup/rust';
import { wordsOf } from '../setup/words';
import { openApp } from './openApp';

const LOW = series('Low Tide', 2010, [season(1, [1])]);
const EBB = series('Ebb', 2020, [season(1, [1])]);
const WICK = series('Wick', 2001, [season(1, [1])]);
const TIDES: Universe = {
  name: 'Tide World',
  series: [LOW.key, EBB.key],
  missing: [
    { title: 'High Tide', year: 2015, poster: null },
    { title: 'Flood', year: 2024, poster: null },
  ],
};

async function open(name: string, universes: Universe[]) {
  rustAnswers({
    library: () => madeUpLibrary({ series: [EBB, LOW, WICK], universes }),
    check_library: () => NOTHING_NEW,
  });
  openApp('#/series');
  await userEvent.click(await screen.findByRole('link', { name: new RegExp(name) }));
  await screen.findByRole('heading', { level: 1, name });
}

const part = () => screen.queryByRole('region', { name: 'In the same universe' });

test('the page of a series shows the others of its story world, oldest first', async () => {
  await open('Low Tide', [TIDES]);

  const found = part() as HTMLElement;
  expect(within(found).getByText('Tide World: you have 2 of 4 series')).toBeVisible();
  expect(within(found).getAllByRole('listitem').map(wordsOf)).toEqual([
    'High Tide2015You don’t have it',
    'Ebb2020',
    'Flood2024You don’t have it',
  ]);
});

test('one that is there opens its page, and a missing one can not be pressed', async () => {
  await open('Low Tide', [TIDES]);

  const links = within(part() as HTMLElement).getAllByRole('link');
  expect(links).toHaveLength(1);
  await userEvent.click(links[0] as HTMLElement);

  expect(await screen.findByRole('heading', { level: 1, name: 'Ebb' })).toBeVisible();
  expect(
    within(part() as HTMLElement).getByRole('link', { name: /Low Tide/ }),
  ).toBeVisible();
});

test('a series of no known story world has no such part', async () => {
  await open('Wick', [TIDES]);

  expect(part()).toBeNull();
});
