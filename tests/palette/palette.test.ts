import { globSync, readFileSync } from 'node:fs';
import { describe, expect, test } from 'vitest';
import { strayColors } from './strayColors';

const TOKENS = 'src/styles/tokens.css';

describe('finding colors that bypass the palette', () => {
  test.each([
    ['color: #ff0000;', '#ff0000'],
    ['className="bg-[#abc]"', '#abc'],
    ['background: rgb(1 2 3);', 'rgb('],
    ['fill: hsla(1, 2%, 3%, 1);', 'hsla('],
    ['border-color: oklch(0.7 0.1 200);', 'oklch('],
    ['<path fill="white" />', 'fill="white"'],
    ['<path stroke="red" />', 'stroke="red"'],
  ])('%s is caught', (source, color) => {
    expect(strayColors(source)).toEqual([color]);
  });

  test.each([
    'color: var(--color-main);',
    '<path fill="none" stroke="currentColor" />',
    '<circle fill="var(--color-text)" />',
    '<a href="#/movies">',
    'className="bg-surface text-text"',
  ])('%s is allowed', (source) => {
    expect(strayColors(source)).toEqual([]);
  });
});

test('no screen uses a color outside the palette', () => {
  const files = globSync('{src/**/*.{ts,tsx,css},index.html}').filter(
    (file) => file.replaceAll('\\', '/') !== TOKENS,
  );
  expect(files.length).toBeGreaterThan(5);

  const found = files.flatMap((file) =>
    strayColors(readFileSync(file, 'utf8')).map((color) => `${file}: ${color}`),
  );

  expect(found).toEqual([]);
});

test('the window opens in the background color, so it never flashes white', () => {
  const tauri = JSON.parse(readFileSync('src-tauri/tauri.conf.json', 'utf8'));
  const background = /--color-background:\s*(#[0-9a-f]{6})/i.exec(
    readFileSync(TOKENS, 'utf8'),
  )?.[1];

  expect(background).toBeDefined();
  expect(tauri.app.windows[0].backgroundColor.toLowerCase()).toBe(
    background?.toLowerCase(),
  );
});
