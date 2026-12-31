import { mkdirSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterEach, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
import { fillInFolders } from './folders';
import { makeMedia } from './madeUpMedia';

const disk = makeTestFolder();
let app: AppWindow | undefined;

async function openLibrary(name: string) {
  const media = join(disk.path, `${name}-media`);
  makeMedia(media);
  const window = await openAppWindow(join(disk.path, name));
  app = window;
  await fillInFolders(window, media);
  return window;
}

afterEach(async () => {
  await app?.close();
  app = undefined;
});

/** What can be pressed and shows, by its cursor. */
const CURSORS = `
  const shows = (one) => one.checkVisibility() && one.getBoundingClientRect().width > 0;
  const all = [...document.querySelectorAll('a[href], button, label:has(input[type=radio])')];
  const wrong = all.filter((one) => {
    const isOff = one.matches(':disabled, [aria-disabled=true], :has(input:disabled)');
    return shows(one) && getComputedStyle(one).cursor !== (isOff ? 'default' : 'pointer');
  });
  return [all.filter(shows).length, wrong.map((one) => one.outerHTML.slice(0, 120))];
`;

/** Writes down every animation that starts. */
const WATCH = `
  window.moved = [];
  document.addEventListener('animationstart', ({ target, animationName }) =>
    window.moved.push([target.localName, animationName, target.dataset.slide]));
`;
const moved = (window: AppWindow) =>
  window.page.executeScript<string[][]>('return window.moved');

test('the hand shows over all that can be pressed, and the page slides', async () => {
  const window = await openLibrary('moving');
  const check = async (page: string, least: number) => {
    const [count = 0, wrong] =
      await window.page.executeScript<[number, string[]]>(CURSORS);
    expect(wrong, page).toEqual([]);
    expect(count, page).toBeGreaterThanOrEqual(least);
  };
  await check('folders', 10);
  await window.press('//button[. = "Scan my folders"]');
  await window.see('//h1[. = "Your library is ready"]');
  await check('Home', 10);

  await window.page.executeScript(WATCH);
  await window.open('Series');
  // An animation starts with the next picture of the window.
  await expect.poll(() => moved(window)).toContainEqual(['main', 'slide-in', 'forward']);
  await expect.poll(() => moved(window)).toContainEqual(['span', 'glide-in', null]);
  await check('Series', 8);
  await window.open('Movies');
  await expect.poll(() => moved(window)).toContainEqual(['main', 'slide-in', 'back']);
  await check('Movies', 12);
  await window.open('Settings');
  await check('Settings', 6);

  await window.open('Series');
  await window.press('//a[starts-with(@aria-label, "Northern Lights")]');
  await window.see('//section[@aria-label = "Season 1"]//li[8]');
  await check('a series', 16);
});

test('nothing slides for a viewer who turned animations off', async () => {
  const settings = join(disk.path, 'settings');
  mkdirSync(join(settings, 'gtk-3.0'), { recursive: true });
  writeFileSync(
    join(settings, 'gtk-3.0', 'settings.ini'),
    '[Settings]\ngtk-enable-animations=0\n',
  );
  const before = process.env.XDG_CONFIG_HOME;
  process.env.XDG_CONFIG_HOME = settings;
  try {
    const window = await openAppWindow(join(disk.path, 'still'));
    app = window;
    await window.see('//h1');
    const isReduced = await window.page.executeScript(
      'return matchMedia("(prefers-reduced-motion: reduce)").matches',
    );
    expect(isReduced).toBe(true);

    await window.page.executeScript(WATCH);
    await window.open('Movies');
    await window.see('//h1[. = "Movies"]');
    await new Promise((done) => setTimeout(done, 500));
    expect(await moved(window)).toEqual([]);
  } finally {
    if (before === undefined) {
      delete process.env.XDG_CONFIG_HOME;
    } else {
      process.env.XDG_CONFIG_HOME = before;
    }
  }
});
