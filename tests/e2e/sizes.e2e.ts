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

/** Where the parts of Settings and their titles stand, from the left and the top of the page. */
const PARTS = `
  const main = document.querySelector('main');
  main.scrollTop = 0;
  const page = main.querySelector('h1').closest('.flex-col').getBoundingClientRect();
  const parts = [...main.querySelectorAll('section')].map((part) => {
    const [title, card] = [...part.children].map((one) => one.getBoundingClientRect());
    return {
      name: part.querySelector('h2').textContent,
      left: Math.round(card.left - page.left),
      right: Math.round(page.right - card.right),
      top: Math.round(card.top),
      isUnderItsTitle: card.top >= title.bottom && card.left === title.left,
    };
  });
  return parts;
`;

type Part = Record<'left' | 'right' | 'top', number> & {
  name: string;
  isUnderItsTitle: boolean;
};

test('Settings has two columns that fill a wide window, and one in a small one', async () => {
  await app.open('Settings');
  for (const { width, height } of SIZES) {
    await app.resize({ width, height });
    const parts = await app.page.executeScript<Part[]>(PARTS);
    const first = parts.filter(({ left }) => left === 0).map(({ name }) => name);
    const last = parts.filter(({ right }) => right === 0).map(({ name }) => name);

    expect(parts.every(({ isUnderItsTitle }) => isUnderItsTitle)).toBe(true);
    if (width < 1280) {
      expect(first).toEqual(last);
      expect(first).toHaveLength(5);
    } else {
      expect(first).toEqual(['Your folders', 'Names and posters']);
      expect(last).toEqual(['Trackema account', 'Notifications', 'About']);
      expect(parts[2]?.top).toBe(parts[0]?.top);
    }
  }
});

const boxesOf = (paths: string[]) =>
  app.page.executeScript<DOMRect[][]>(
    `return arguments[0].map((path) =>
       [...document.querySelectorAll(path)].map((one) => one.getBoundingClientRect().toJSON()));`,
    paths,
  );

test('the arrows of the large picture show at once, and no word or button is under them', async () => {
  for (const { width, height } of SIZES) {
    await app.resize({ width, height });
    for (const page of ['Home', 'Movies']) {
      await app.open(page);
      const [arrows = [], words = []] = await boxesOf([
        'main button[aria-label^="Next: "], main button[aria-label^="Before: "]',
        'main section:first-of-type :is(h1, h2, p, a, button)',
      ]);

      expect(arrows).toHaveLength(2);
      expect(words.length).toBeGreaterThan(3);
      for (const arrow of arrows) {
        expect(arrow.left).toBeGreaterThanOrEqual(0);
        expect(arrow.right).toBeLessThanOrEqual(width);
        for (const word of words) {
          const isBeside = word.right <= arrow.left || word.left >= arrow.right;
          const isAboveOrUnder = word.bottom <= arrow.top || word.top >= arrow.bottom;
          expect(isBeside || isAboveOrUnder, `${page} at ${width}`).toBe(true);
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
