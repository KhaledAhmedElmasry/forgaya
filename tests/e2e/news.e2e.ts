import { type ChildProcess, spawn } from 'node:child_process';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  type AppWindow,
  environment,
  makeTestFolder,
  openAppWindow,
  PROGRAM,
} from './appWindow';
import { testBrowser } from './browser';
import { type FakeTmdb, startFakeTmdb } from './fakeTmdb';
import { type FakeTrackIt, startFakeTrackIt } from './fakeTrackIt';
import { fillInFolders, getNames } from './folders';
import { makeMedia } from './madeUpMedia';
import { hasWindow, isRunning, pressClose } from './processes';

const EMAIL = 'viewer@example.com';

/** Series of madeUpTmdb.ts, and one that only the website knows. */
const LIGHTS = 202;
const CLOCKMAKERS = 203;
const TIDE_POOL = 204;
const LETTERS = 909;

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
const data = join(disk.path, 'data');
const desktop = join(disk.path, 'desktop.txt');
const browser = testBrowser(disk.path);
let tmdb: FakeTmdb;
let trackit: FakeTrackIt;
let app: AppWindow;
let standIns: Parameters<typeof openAppWindow>[1];

beforeAll(async () => {
  makeMedia(media);
  tmdb = await startFakeTmdb();
  trackit = await startFakeTrackIt();
  trackit.addAccount(EMAIL, 'madeup1234');
  trackit.inBrowser(EMAIL);
  const first = { season: 1, episode: 1 };
  for (const [tmdbId, title] of [
    [LIGHTS, 'Northern Lights'],
    [CLOCKMAKERS, 'The Clockmakers'],
    [TIDE_POOL, 'Tide Pool'],
    [LETTERS, 'Letters to Nobody'],
  ] as const) {
    account().setWatched({ mediaType: 'tv', tmdbId, title }, true, first);
  }
  account().newEpisode(
    LETTERS,
    'Letters to Nobody',
    { season: 1, episode: 8 },
    {
      name: 'Homeward',
      minutesAgo: 8 * 24 * 60,
      read: true,
    },
  );
  account().newEpisode(
    CLOCKMAKERS,
    'The Clockmakers',
    { season: 1, episode: 10 },
    {
      name: 'Second Bell',
      minutesAgo: 25 * 60,
    },
  );

  standIns = {
    tmdb: tmdb.address,
    trackit: trackit.address,
    browser: browser.file,
    desktop,
    hasTray: true,
  };
  app = await openAppWindow(data, standIns);
  await fillInFolders(app, media);
  await app.press('//button[. = "Scan my folders"]');
  await app.see('//h1[. = "Your library is ready"]');
  await getNames(app);
}, 60_000);

afterAll(async () => {
  await app?.close();
  await tmdb?.stop();
  await trackit?.stop();
  disk.remove();
});

const account = () => trackit.account(EMAIL);
const SOON = { timeout: 10_000, interval: 100 };
const NEW = '//nav//a[contains(., "Notifications")]//span[contains(., " new")]';
const rowOf = (title: string) => `//main//li[contains(., "${title}")]`;
const switchOf = (title: string) =>
  `//main//button[@role = "switch" and @aria-label = "New episodes of ${title}"]`;
const isOn = async (path: string) =>
  (await (await app.see(path)).getAttribute('aria-checked')) === 'true';
const onDesktop = () => (existsSync(desktop) ? readFileSync(desktop, 'utf8') : '');

/** Asks the website now, as the app does by itself every few minutes. */
const sync = () =>
  app.page.executeAsyncScript(
    `const done = arguments[0];
     window.__TAURI_INTERNALS__.invoke('sync_now').then(() => done(), done);`,
  );

test('without an account the page leads to the login', async () => {
  await app.open('Notifications');
  await app.see('//main//h2[. = "Hear when a new episode is out"]');
  await app.takePictures('news-logged-out');

  await app.press('//main//a[. = "Go to Settings"]');
  await app.press('//main//button[. = "Log in with Trackema"]');
  await browser.follow();
  await app.see(`//main//span[. = "${EMAIL}"]`);
});

test('the list of the website is here, with how much of it is new', async () => {
  await app.open('Notifications');

  expect(await app.text(rowOf('The Clockmakers'))).toContain(
    'Season 1, episode 10 is out: Second Bell',
  );
  expect(await app.text(rowOf('Letters to Nobody'))).not.toContain('New');
  expect(await app.text(NEW)).toContain('1');
  // They were there before Forgaya was, so Windows says nothing about them.
  expect(onDesktop()).toBe('');
});

test('a new episode comes by itself, into the list and to the desktop', async () => {
  account().newEpisode(
    LIGHTS,
    'Northern Lights',
    { season: 3, episode: 6 },
    {
      name: 'The Quiet Hour',
    },
  );
  await sync();

  await expect
    .poll(onDesktop, SOON)
    .toBe('Northern Lights | Season 3, episode 6 is out: The Quiet Hour\n');
  await app.see(rowOf('The Quiet Hour'));
  await expect.poll(() => app.text(NEW), SOON).toContain('2');
  await app.takePictures('news');

  await sync();
  await sync();
  expect(onDesktop().split('\n')).toHaveLength(2);
});

test('a switch is the same here and on the website, in both ways', async () => {
  expect(await isOn(switchOf('Tide Pool'))).toBe(true);
  await app.press(switchOf('Tide Pool'));
  await expect.poll(() => account().isTold(TIDE_POOL), SOON).toBe(false);
  expect(await isOn(switchOf('Tide Pool'))).toBe(false);
  // Also one without files on this computer.
  await app.press(switchOf('Letters to Nobody'));
  await expect.poll(() => account().isTold(LETTERS), SOON).toBe(false);
  await app.takePicture('news-switched');

  await app.open('Series');
  await app.press('//main//ul//a[starts-with(@aria-label, "Tide Pool")]');
  const own = '//main//button[@role = "switch"]';
  expect(await isOn(own)).toBe(false);
  await app.takePictures('series-switch');

  account().tell(TIDE_POOL, true);
  await sync();
  await expect.poll(() => isOn(own), SOON).toBe(true);
  await app.press(own);
  await expect.poll(() => account().isTold(TIDE_POOL), SOON).toBe(false);
});

test('what is read or deleted on one side is so on the other', async () => {
  await app.open('Notifications');
  await app.press(
    `${rowOf('Letters to Nobody')}//button[@aria-label = "Delete this notification"]`,
  );
  await expect.poll(() => account().notices(), SOON).toBe(2);

  await app.press(`${rowOf('The Quiet Hour')}//a`);
  await app.see('//h1[. = "Northern Lights"]');
  await expect.poll(() => account().unread(), SOON).toBe(1);

  account().readAll();
  await sync();
  const badges = () =>
    app.page.executeScript(
      `return document.querySelectorAll('nav a span.bg-main.rounded-full.animate-pop').length`,
    );
  await expect.poll(badges, SOON).toBe(0);

  await app.open('Notifications');
  await app.press('//main//button[. = "Select"]');
  await app.takePicture('news-select');
  await app.press('//main//button[. = "Select all"]');
  await app.press('//main//button[. = "Delete 2"]');
  await app.see('//main//h2[. = "Nothing new yet"]');
  await expect.poll(() => account().notices(), SOON).toBe(0);
  await app.takePictures('news-empty');
});

test('without the website the change is taken back, and it says why', async () => {
  await trackit.goDown();
  await app.press(switchOf('Northern Lights'));

  await app.see('//main//p[contains(., "Trackema can not be reached.")]');
  expect(await isOn(switchOf('Northern Lights'))).toBe(true);
  await trackit.comeBack();
});

test('closed, it goes on near the clock and still tells of a new episode', async () => {
  pressClose(app.program);
  await expect.poll(() => hasWindow(app.program), SOON).toBe(false);
  expect(isRunning(app.program)).toBe(true);

  account().newEpisode(CLOCKMAKERS, 'The Clockmakers', { season: 2, episode: 1 });
  await sync();
  await expect
    .poll(onDesktop, SOON)
    .toContain('The Clockmakers | Season 2 has started: Quiet Water\n');
  expect(hasWindow(app.program)).toBe(false);
});

test('opened again, it is the same Forgaya, as the viewer left it', async () => {
  writeFileSync(join(media, 'Films', 'Winter Compass (2024).mkv'), 'a new one');
  const second: ChildProcess = spawn(PROGRAM, [], {
    env: environment(data, standIns),
    stdio: 'ignore',
  });
  const ended = new Promise((end) => second.once('exit', end));

  await expect.poll(() => hasWindow(app.program), SOON).toBe(true);
  await ended;
  await app.see(rowOf('Season 2 has started: Quiet Water'));
  // What came into the folders meanwhile is there too.
  await app.open('Movies');
  await app.see('//main//li[contains(., "Winter Compass")]');
});

test('Settings turns them off for the desktop alone', async () => {
  await app.open('Settings');
  await app.press('//main//section[h2[. = "Notifications"]]//button[@role = "switch"]');
  await app.takePictures('settings-news');
  const before = onDesktop();
  account().newEpisode(LIGHTS, 'Northern Lights', { season: 3, episode: 7 });
  await sync();

  await expect.poll(() => app.text(NEW), SOON).toContain('2');
  expect(onDesktop()).toBe(before);
});
