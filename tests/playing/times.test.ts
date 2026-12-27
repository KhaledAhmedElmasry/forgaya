import '@/shared/text';
import { renderHook } from '@testing-library/react';
import { expect, test } from 'vitest';
import { clock, useTimeWords } from '@/shared/library/useTimeWords';

const { left, length } = renderHook(useTimeWords).result.current;

test.each([
  [0, '0:00'],
  [9, '0:09'],
  [1660, '27:40'],
  [3600, '1:00:00'],
  [3849, '1:04:09'],
  [36_000, '10:00:00'],
])('%s seconds read as %s', (seconds, words) => {
  expect(clock(seconds)).toBe(words);
});

test.each([
  [{ seconds: 0, length: 2880 }, '48 min left'],
  [{ seconds: 1, length: 2880 }, '48 min left'],
  [{ seconds: 60, length: 2880 }, '47 min left'],
  [{ seconds: 1660, length: 2700 }, '17 min left'],
  [{ seconds: 0, length: 4320 }, '1 h 12 left'],
  [{ seconds: 0, length: 3590 }, '1 h left'],
  [{ seconds: 0, length: 7200 }, '2 h left'],
  [{ seconds: 2870, length: 2880 }, '1 min left'],
  [{ seconds: 2880, length: 2880 }, '1 min left'],
])('%o reads as %s', (position, words) => {
  expect(left(position)).toBe(words);
});

test.each([
  [0.3, '1 min'],
  [46, '46 min'],
  [120, '2 h'],
  [124.4, '2 h 4 min'],
])('%s minutes read as %s', (minutes, words) => {
  expect(length(minutes)).toBe(words);
});
