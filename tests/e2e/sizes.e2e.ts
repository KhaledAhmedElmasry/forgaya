import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
import { testBrowser } from './browser';
import { type FakeTmdb, startFakeTmdb } from './fakeTmdb';
import { type FakeTrackIt, startFakeTrackIt } from './fakeTrackIt';
import { fillInFolders, getNames } from './folders';
import { makeMedia } from './madeUpMedia';

const LONG =
  'The Extraordinary And Almost Completely True Voyage Of A Very Small Lighthouse';

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
const browser = testBrowser(disk.path);
let tmdb: FakeTmdb;
let trackit: FakeTrackIt;
let app: AppWindow;

beforeAll(async () => {
  makeMedia(media);
  writeFileSync(join(media, 'Films', `${LONG} (2012).mkv`), 'a long one');
  const season = join(media, 'Shows', `${LONG} Goes On (2013)`, 'Season 1');
  mkdirSync(season, { recursive: true });
  writeFileSync(join(season, 'S01E01.mkv'), 'a long one');

  tmdb = await startFakeTmdb();
  trackit = await startFakeTrackIt();
  const email = `${'a-very-long-address-of-a-viewer-'.repeat(2)}@example.com`;
  trackit.addAccount(email, 'madeup1234', false);
  trackit.inBrowser(email);
  const account = trackit.account(email);
  // More series than fit, and very long names among them.
  for (let number = 0; number < 14; number += 1) {
    const title = number % 3 === 0 ? `${LONG} ${number}` : `Series ${number}`;
    const tmdbId = 201 + number;
    account.setWatched({ mediaType: 'tv', tmdbId, title }, true, {
      season: 1,
      episode: 1,
    });
    const read = number % 4 === 0;
    const name = number % 3 === 0 ? LONG : 'Home';
    const about = { name, read, minutesAgo: number * 900 };
    account.newEpisode(tmdbId, title, { season: 12, episode: number + 1 }, about);
  }
  app = await openAppWindow(join(disk.path, 'data'), {
    tmdb: tmdb.address,
    trackit: trackit.address,
    browser: browser.file,
  });
  await fillInFolders(app, media);
  await app.press('//button[. = "Scan my folders"]');
  await app.see('//h1[. = "Your library is ready"]');
  await getNames(app);
  await app.open('Settings');
  await app.press('//main//button[. = "Log in with Trackema"]');
  await browser.follow();
  await app.see('//main//button[. = "Check now"]');
});

afterAll(async () => {
  await app?.close();
  await tmdb?.stop();
  await trackit?.stop();
  disk.remove();
});

/**
 * What a viewer would call wrong on the page that is open: something that sticks out of its
 * place, words that are cut off or lie over each other, and a picture that is pulled wide.
 */
const FAULTS = `
  const faults = [];
  const name = (one) => one.localName + ' ' + (one.innerText || one.getAttribute('aria-label') || one.className).trim().slice(0, 60);
  const main = document.querySelector('main');
  const box = (one) => one.getBoundingClientRect();
  const shows = (one) => one.checkVisibility({ opacityProperty: true }) && box(one).width > 0;
  const edge = main.getBoundingClientRect();

  if (document.documentElement.scrollWidth > innerWidth) faults.push('the window scrolls sideways');
  if (main.scrollWidth > main.clientWidth) faults.push('the page scrolls sideways');

  for (const one of main.querySelectorAll('a, button, h1, h2, p, label, li, img, input, section')) {
    if (!shows(one) || one.closest('.sr-only')) continue;
    const { left, right } = box(one);
    if (left < edge.left - 1 || right > edge.right + 1) faults.push('sticks out: ' + name(one));
  }
  // A card may reach a little into the space beside it, as the one of a set does.
  for (const one of document.querySelectorAll('a, button, label, h1, h2, nav, nav *')) {
    const style = getComputedStyle(one);
    if (!shows(one) || style.display.includes('inline') && style.display !== 'inline-flex') continue;
    if (one.closest('.truncate, .sr-only, svg') || one.matches('.group')) continue;
    if (one.scrollWidth > one.clientWidth + 1 && style.overflowX !== 'auto') faults.push('cut off: ' + name(one));
  }
  for (const field of document.querySelectorAll('input[placeholder]')) {
    const style = getComputedStyle(field);
    const pen = document.createElement('canvas').getContext('2d');
    pen.font = style.font;
    const room = field.clientWidth - parseFloat(style.paddingLeft) - parseFloat(style.paddingRight);
    if (shows(field) && pen.measureText(field.placeholder).width > room) faults.push('cut off: ' + field.placeholder);
  }
  for (const picture of main.querySelectorAll('img')) {
    if (picture.naturalWidth > 0 && !['cover', 'contain'].includes(getComputedStyle(picture).objectFit)) {
      const { width, height } = box(picture);
      const pulled = width / height / (picture.naturalWidth / picture.naturalHeight);
      if (Math.abs(pulled - 1) > 0.02) faults.push('pulled: ' + picture.src);
    }
  }
  const words = [...main.querySelectorAll('h1, h2, p, button, a[class*=presses], [role=combobox]')].filter(shows);
  const bar = document.querySelector('search');
  if (bar) words.push(bar);
  for (const [index, one] of words.entries()) {
    for (const other of words.slice(index + 1)) {
      if (one.contains(other) || other.contains(one)) continue;
      // The play button lies over its row on purpose, and the round ones over a picture.
      if ([one, other].some((it) => it.matches('[data-row], .absolute:not(search)'))) continue;
      const [a, b] = [box(one), box(other)];
      const wide = Math.min(a.right, b.right) - Math.max(a.left, b.left);
      const high = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
      if (wide > 2 && high > 2 && main.scrollTop === 0) faults.push('over each other: ' + name(one) + ' | ' + name(other));
    }
  }
  return faults;
`;

/** The page of a window that fills a screen at 100, 125 and 150%, and two at the ends. */
const SIZES = [
  { name: 'the smallest', width: 960, height: 600 },
  { name: 'a small laptop, or 1920 at 150%', width: 1280, height: 680 },
  { name: '1920 at 125%', width: 1536, height: 824 },
  { name: '1920 at 100%', width: 1920, height: 1040 },
  { name: 'a very wide one', width: 2560, height: 1080 },
];

const PAGES: [name: string, open: () => Promise<unknown>][] = [
  ['home', () => app.open('Home')],
  ['movies', () => app.open('Movies')],
  [
    'long-movie',
    async () => {
      await app.open('Movies');
      await app.press(`//main//ul//a[contains(., "${LONG}")]`);
      await app.see(`//h1[contains(., "${LONG}")]`);
    },
  ],
  [
    'set',
    async () => {
      await app.open('Movies');
      await app.press('//main//ul//a[contains(., "Paper Lantern")]');
      await app.see('//h1[contains(., "Lantern")]');
    },
  ],
  ['shows', () => app.open('Series')],
  [
    'series',
    async () => {
      await app.open('Series');
      await app.press('//main//ul//a[starts-with(@aria-label, "Northern Lights")]');
      await app.see('//h1[. = "Northern Lights"]');
    },
  ],
  ['notifications', () => app.open('Notifications')],
  [
    'notifications-select',
    async () => {
      await app.press('//main//button[. = "Select"]');
      await app.press('//main//button[. = "Select all"]');
    },
  ],
  ['settings', () => app.open('Settings')],
  [
    'account',
    async () => {
      const card = await app.see('//main//section[h2[. = "Trackema account"]]');
      await app.page.executeScript('arguments[0].scrollIntoView()', card);
    },
  ],
];

test.each(SIZES)('everything fits in $name', async ({ width, height }) => {
  await app.resize({ width, height });
  const all: Record<string, string[]> = {};
  for (const [name, open] of PAGES) {
    await open();
    if (name !== 'account') {
      await app.page.executeScript('document.querySelector("main").scrollTop = 0');
    }
    await app.takePicture(`size-${width}-${name}`);
    const faults = await app.page.executeScript<string[]>(FAULTS);
    if (faults.length > 0) {
      all[name] = faults;
    }
  }
  expect(all).toEqual({});
});

/** The one block of Settings: how it stands on the page, and what is at its right edge. */
const BLOCK = `
  const main = document.querySelector('main');
  main.scrollTop = 0;
  const box = (one) => one.getBoundingClientRect();
  const parts = [...main.querySelectorAll('section')];
  const block = parts[0].parentElement;
  const page = box(main);
  const style = getComputedStyle(main);
  return {
    names: parts.map((part) => part.querySelector('h2').textContent),
    isOne: parts.every((part) => part.parentElement === block),
    holes: parts.slice(1).map((part, at) => Math.round(box(part).top - box(parts[at]).bottom)),
    left: Math.round(box(block).left - page.left - parseFloat(style.paddingLeft)),
    right: Math.round(page.left + main.clientWidth - parseFloat(style.paddingRight) - box(block).right),
    width: Math.round(box(block).width),
    title: Math.round(box(main.querySelector('h1')).left - box(block).left),
    ends: [...block.querySelectorAll('[data-action]')].map((one) => Math.round(box(block).right - box(one).right)),
  };
`;

type Block = Record<'left' | 'right' | 'width' | 'title', number> & {
  names: string[];
  isOne: boolean;
  holes: number[];
  ends: number[];
};

test('Settings is one block in the middle, and all its buttons end on one line', async () => {
  await app.open('Settings');
  for (const { width, height, name } of SIZES) {
    await app.resize({ width, height });
    const block = await app.page.executeScript<Block>(BLOCK);

    expect(block.names, name).toEqual([
      'Your folders',
      'Names and posters',
      'Trackema account',
      'Notifications',
      'About',
    ]);
    expect(block.isOne, name).toBe(true);
    expect(new Set(block.holes), name).toEqual(new Set([0]));
    expect(Math.abs(block.left - block.right), name).toBeLessThanOrEqual(1);
    expect(block.width, name).toBeLessThanOrEqual(1240);
    expect(block.title, name).toBe(0);
    expect(block.ends.length, name).toBeGreaterThanOrEqual(6);
    expect(new Set(block.ends).size, name).toBe(1);
  }
});

const boxesOf = (paths: string[]) =>
  app.page.executeScript<DOMRect[][]>(
    `return arguments[0].map((path) =>
       [...document.querySelectorAll(path)].map((one) => one.getBoundingClientRect().toJSON()));`,
    paths,
  );

test('the way between the large pictures stands inside the picture, apart from the words', async () => {
  for (const { width, height } of SIZES) {
    await app.resize({ width, height });
    for (const page of ['Home', 'Movies']) {
      await app.open(page);
      const where = `${page} at ${width}`;
      const [cards = [], pages = [], arrows = [], dots = [], words = []] = await boxesOf([
        'main section[data-stage]',
        'main ul',
        'main button[aria-label^="Next: "], main button[aria-label^="Before: "]',
        'main section[data-stage] fieldset',
        'main [data-words] :is(h1, h2, p, a, button)',
      ]);
      const [card] = cards;
      const [before, next] = arrows.toSorted((a, b) => a.left - b.left);
      if (!card || !before || !next || !dots[0]) {
        throw new Error(`${where}: something of the large picture is not there`);
      }

      // The picture takes all the width that the page has.
      expect(card.right, where).toBe(
        Math.max(...[card, ...pages].map((one) => one.right)),
      );
      // Both arrows are as far from their side of the picture, and half way down.
      expect(before.left - card.left, where).toBeGreaterThanOrEqual(8);
      expect(card.right - next.right, where).toBeCloseTo(before.left - card.left, 0);
      for (const { top, bottom } of [before, next]) {
        expect((top + bottom) / 2, where).toBeCloseTo((card.top + card.bottom) / 2, 0);
      }
      // The dots are in the middle, near the lower edge.
      const [row] = dots;
      expect((row.left + row.right) / 2, where).toBeCloseTo(
        (card.left + card.right) / 2,
        0,
      );
      expect(card.bottom - row.bottom, where).toBeGreaterThanOrEqual(12);
      expect(card.bottom - row.bottom, where).toBeLessThanOrEqual(24);

      expect(words.length).toBeGreaterThan(3);
      for (const control of [before, next, row]) {
        for (const word of words) {
          const isBeside = word.right <= control.left || word.left >= control.right;
          const isAboveOrUnder = word.bottom <= control.top || word.top >= control.bottom;
          expect(isBeside || isAboveOrUnder, where).toBe(true);
        }
      }
    }
  }
});

test('the bar that scrolls is ours, takes the same room on every page, and has no arrows', async () => {
  await app.resize({ width: 1280, height: 680 });
  for (const page of ['Home', 'Movies', 'Notifications', 'Settings']) {
    await app.open(page);
    const [bar, step] = await app.page.executeScript<[number, string]>(
      `const main = document.querySelector('main');
       return [main.offsetWidth - main.clientWidth, getComputedStyle(main, '::-webkit-scrollbar-button').display];`,
    );
    expect(bar, page).toBe(12);
    expect(step, page).toBe('none');
  }
});

test('the menu has no gap on a page without the search', async () => {
  const top = async () => (await boxesOf(['nav a']))[0]?.[0]?.top ?? 0;
  await app.open('Home');
  await expect.poll(top).toBe(168);
  await app.open('Settings');
  // The search is 44 high, with 12 under it.
  await expect.poll(top).toBe(168 - 56);
  await app.open('Movies');
  await expect.poll(top).toBe(168);
});
