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

const palette = new Map(
  [...readFileSync(TOKENS, 'utf8').matchAll(/--color-([a-z]+):\s*(#[0-9a-f]{6})/g)].map(
    ([, name, color]) => [name, color] as const,
  ),
);

/** How far two colors are apart for the eye, by the rules of WCAG. */
function contrast(one: string, other: string) {
  const light = (name: string) => {
    const color = palette.get(name) ?? 'none';
    const [red = 0, green = 0, blue = 0] = [1, 3, 5]
      .map((at) => Number.parseInt(color.slice(at, at + 2), 16) / 255)
      .map((part) => (part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4));
    return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
  };
  const [dark = 0, bright = 0] = [light(one), light(other)].toSorted((a, b) => a - b);
  return (bright + 0.05) / (dark + 0.05);
}

describe('the colors of a warning and of an error', () => {
  test('are the softer ones that the owner chose', () => {
    expect(palette.get('warning')).toBe('#d9bc8a');
    expect(palette.get('danger')).toBe('#d98c97');
  });

  test.each(['warning', 'danger'])('%s is easy to see on every background', (color) => {
    for (const behind of ['deep', 'background', 'surface', 'raised']) {
      expect(contrast(color, behind), behind).toBeGreaterThan(4.5);
    }
  });

  test('are only a small mark or a line around a button, and never fill anything', () => {
    const uses = globSync('src/**/*.tsx').flatMap((file) => {
      const words =
        readFileSync(file, 'utf8').match(/[\w:-]*-(?:warning|danger)\b/g) ?? [];
      return words.map((word) => `${file.replaceAll('\\', '/')}: ${word}`);
    });

    expect(uses.toSorted()).toEqual([
      'src/shared/ui/Button.tsx: border-danger',
      'src/shared/ui/Notice.tsx: text-danger',
      'src/shared/ui/Notice.tsx: text-warning',
    ]);
  });
});

// Windows draws the open list of a `<select>` in its own colors. `Choice` is ours.
test('no screen uses a list that the system draws', () => {
  const files = globSync('src/**/*.tsx');
  expect(files.length).toBeGreaterThan(5);

  const found = files.filter((file) =>
    /<(select|datalist)\b/.test(readFileSync(file, 'utf8')),
  );
  expect(found).toEqual([]);
});

// With one of these two, Windows draws its own bar again, with arrows and a gray strip.
test('the bar that scrolls is never the one of the system', () => {
  const found = globSync('src/**/*.{tsx,css}').filter((file) =>
    /scrollbar-(?:color|width)\s*:|scrollbar-(?:thin|none)\b/.test(
      readFileSync(file, 'utf8'),
    ),
  );

  expect(found).toEqual([]);
});

/** The part of a file name after `src/`, the same on every system. */
const fromSrc = (file: string) => file.replaceAll('\\', '/').replace('src/', '');

// The owner’s rule: the main color is for what the viewer does, what is on, and how far it is.
test('the main color is only on the main button, a switch that is on, and progress', () => {
  const uses = globSync('src/**/*.tsx').filter((file) =>
    /(?:text|bg|border|outline|accent|from|via|to|fill)-main\b/.test(
      readFileSync(file, 'utf8'),
    ),
  );

  expect(uses.map(fromSrc).toSorted()).toEqual([
    'pages/folders/SubfolderChoice.tsx',
    'pages/notifications/NoticeRow.tsx',
    'shared/playing/ProgressBar.tsx',
  ]);
});

test('words come in the sizes of DESIGN.md, and in no size between them', () => {
  const files = globSync('src/**/*.tsx');
  const found = files.flatMap((file) =>
    (
      readFileSync(file, 'utf8').match(/\btext-(?:\[[\d(c][^\]]*\]|xs|xl|\dxl)/g) ?? []
    ).map((size) => `${fromSrc(file)}: ${size}`),
  );

  expect(found).toEqual([]);
});

test('quiet words are easy to read on every dark background', () => {
  const mixed =
    /--color-quiet:\s*color-mix\(\s*in srgb,\s*var\(--color-text\) (\d+)%/.exec(
      readFileSync(TOKENS, 'utf8'),
    );
  const share = Number(mixed?.[1]) / 100;
  const [text, info] = [palette.get('text') ?? '', palette.get('info') ?? ''];
  const quiet = [1, 3, 5].map((at) => {
    const [one, other] = [text, info].map((color) =>
      Number.parseInt(color.slice(at, at + 2), 16),
    );
    return Math.round((one ?? 0) * share + (other ?? 0) * (1 - share))
      .toString(16)
      .padStart(2, '0');
  });
  palette.set('quiet', `#${quiet.join('')}`);

  for (const behind of ['deep', 'background', 'surface', 'raised', 'line']) {
    expect(contrast('quiet', behind), behind).toBeGreaterThan(4.5);
  }
});
