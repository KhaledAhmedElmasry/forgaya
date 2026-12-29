import { expect, test } from 'vitest';
import type { Watch } from '@/shared/bridge/library';
import { continueList } from '@/shared/playing/continueList';
import { episode, madeUpLibrary, movie, series, set, UNTOUCHED } from '../setup/rust';

const stopped = (seconds: number, changedAt: number): Watch => ({
  ...UNTOUCHED,
  position: { seconds, length: 6000 },
  changedAt,
});
const watched = (changedAt: number): Watch => ({
  ...UNTOUCHED,
  watched: true,
  changedAt,
});

test('what was played last comes first, with movies inside sets too', () => {
  const ferry = movie('The Long Ferry', 2019, { watch: stopped(60, 100) });
  const lantern = movie('Lantern II', 2004, { watch: stopped(60, 300) });
  const tide = series(
    'Tide',
    2013,
    [{ number: 1, zips: 0, episodes: [episode(1, { watch: watched(200) }), episode(2)] }],
    { next: { season: 1, episode: 2 } },
  );
  const library = madeUpLibrary({
    movies: [{ movie: ferry }, set('Lantern', [movie('Lantern', 2001), lantern])],
    series: [tide],
  });

  const list = continueList(library);

  expect(list.map(({ title }) => title.title)).toEqual([
    'Lantern II',
    'Tide',
    'The Long Ferry',
  ]);
  expect(list[1]?.video).toEqual({
    title: tide.key,
    episode: { season: 1, episode: 2 },
  });
  expect(list[1]?.episode?.first).toBe(2);
});

test('what was never started, or is finished, is not in it', () => {
  const library = madeUpLibrary({
    movies: [
      { movie: movie('Paper Boats', 2011) },
      { movie: movie('Copper Tide', 1999, { watch: watched(100) }) },
    ],
    series: [
      series('New', null, [{ number: 1, zips: 0, episodes: [episode(1)] }], {
        next: { season: 1, episode: 1 },
      }),
      series('Done', null, [
        { number: 1, zips: 0, episodes: [episode(1, { watch: watched(100) })] },
      ]),
    ],
  });

  expect(continueList(library)).toEqual([]);
});

test('a mark that was taken back is no start', () => {
  const touched: Watch = { ...UNTOUCHED, changedAt: 500 };
  const seasons = [
    { number: 1, zips: 0, episodes: [episode(1, { watch: touched }), episode(2)] },
  ];
  const library = madeUpLibrary({
    series: [series('Tide', 2013, seasons, { next: { season: 1, episode: 1 } })],
  });

  expect(continueList(library)).toEqual([]);
});

test('what the viewer took out is not in it', () => {
  const watch = stopped(60, 100);
  const seasons = [{ number: 1, zips: 0, episodes: [episode(1, { watch })] }];
  const next = { season: 1, episode: 1 };
  const library = madeUpLibrary({
    movies: [{ movie: movie('Paper Boats', 2011, { watch, isPutAway: true }) }],
    series: [series('Tide', 2013, seasons, { next, isPutAway: true })],
  });

  expect(continueList(library)).toEqual([]);
});
