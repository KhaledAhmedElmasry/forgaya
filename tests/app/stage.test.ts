import { expect, test } from 'vitest';
import { onStage } from '@/shared/library/shelf/useStage';

const TITLES = ['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J'];

test('eight titles take turns at most', () => {
  expect(onStage(TITLES, 'A', 0)).toEqual(['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H']);
  expect(onStage(['A', 'B'], undefined, 0)).toEqual(['A', 'B']);
});

test('the one that shows keeps its place when it is no longer offered', () => {
  const played = TITLES.filter((title) => title !== 'C');

  expect(onStage(played, 'C', 2)).toEqual(['A', 'B', 'C', 'D', 'E', 'F', 'G', 'H']);
  expect(onStage([], 'C', 2)).toEqual(['C']);
});
