import { expect, test } from 'vitest';
import { nameOfCopy, qualityOf } from '@/shared/playing/copies';

test.each([
  ['D:\\Films\\Paper Boats 1080p.mkv', '1080p'],
  ['D:\\Films\\Paper.Boats.2011.720P.x264.mkv', '720p'],
  ['D:\\Films\\Paper Boats [2160p] [4K].mkv', '4K'],
  ['D:\\Films\\Paper.Boats.UHD.BluRay.mkv', '4K'],
  ['D:\\Films\\Paper Boats 1080i.ts', '1080i'],
  ['/films/Paper Boats (480p).avi', '480p'],
  // The file says nothing, but its folder does.
  ['D:\\Films\\Paper Boats 1080p\\movie.mkv', '1080p'],
  ['D:\\Films 720p\\Paper Boats 1080p\\Paper Boats 576p.mkv', '576p'],
])('%s is %s', (path, quality) => {
  expect(qualityOf(path)).toBe(quality);
});

test.each([
  'D:\\Films\\Paper Boats 2011.mkv',
  'D:\\Films\\The 1080 Steps.mkv',
  'D:\\Films\\Route x720pq.mkv',
  // A folder of the whole shelf says nothing about one copy.
  'D:\\Films 720p\\Paper Boats\\movie.mkv',
])('%s does not say its quality', (path) => {
  expect(qualityOf(path)).toBeNull();
});

test('two copies with the same file name show their folders', () => {
  const first = 'D:\\Films\\Paper Boats A\\movie.mkv';
  const second = 'D:\\Films\\Paper Boats B\\movie.mkv';
  const third = 'D:\\Films\\Boats.mkv';
  const all = [first, second, third].map((path) => ({ path, size: 1 }));

  expect(all.map(({ path }) => nameOfCopy(path, all))).toEqual([
    'Paper Boats A\\movie.mkv',
    'Paper Boats B\\movie.mkv',
    'Boats.mkv',
  ]);
});

test('copies in folders with the same name show the first folder that differs', () => {
  const all = ['Tide\\Season 1\\E01.mkv', 'Tide 1080p\\Season 1\\E01.mkv', 'E01.mkv'].map(
    (path) => ({ path, size: 1 }),
  );

  expect(all.map(({ path }) => nameOfCopy(path, all))).toEqual([
    'Tide\\Season 1\\E01.mkv',
    'Tide 1080p\\Season 1\\E01.mkv',
    'E01.mkv',
  ]);
});
