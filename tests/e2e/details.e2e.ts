import { join } from 'node:path';
import { By, Key } from 'selenium-webdriver';
import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  type AppWindow,
  makeTestFolder,
  NORMAL,
  openAppWindow,
  SMALLEST,
} from './appWindow';
import { type FakeTmdb, startFakeTmdb } from './fakeTmdb';
import { fillInFolders, getNames, rowsOf } from './folders';
import { makeMedia } from './madeUpMedia';

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
const data = join(disk.path, 'data');
let tmdb: FakeTmdb;
let app: AppWindow;

beforeAll(async () => {
  makeMedia(media);
  tmdb = await startFakeTmdb();
  app = await openAppWindow(data, { tmdb: tmdb.address });
  await fillInFolders(app, media);
  await app.press('//button[. = "Scan my folders"]');
  await app.see('//h1[. = "Your library is ready"]');
  await getNames(app);
});

afterAll(async () => {
  await app?.close();
  await tmdb?.stop();
  disk.remove();
});

const SEASONS = '//button[@role = "combobox"]';
const option = (season: string) =>
  `//li[@role = "option" and starts-with(., "${season}")]`;
const row = (name: string) =>
  `//section[@aria-label = "${name}" or .//h2[. = "${name}"]]`;
const labels = (path: string) =>
  app.page.executeScript<string[]>(
    `const found = document.evaluate(arguments[0], document, null, 7, null);
     return Array.from({ length: found.snapshotLength }, (_, index) =>
       found.snapshotItem(index).getAttribute('aria-label'));`,
    path,
  );
/** Whether the pictures there are really drawn, in the width that TMDB gave them. */
const widths = (path: string) =>
  app.page.executeAsyncScript<number[]>(
    `const [path, done] = arguments;
     const found = document.evaluate(path, document, null, 7, null);
     const all = Array.from({ length: found.snapshotLength }, (_, i) => found.snapshotItem(i));
     (async () => {
       for (const picture of all) {
         picture.scrollIntoView({ block: 'center' });
         await picture.decode().catch(() => {});
       }
       document.querySelector('main').scrollTop = 0;
       done(all.map((picture) => picture.naturalWidth));
     })();`,
    path,
  );
const scrolled = () =>
  app.page.executeScript<number>('return document.querySelector("main").scrollTop');
const scrollTo = (top: number) =>
  app.page.executeScript('document.querySelector("main").scrollTop = arguments[0]', top);

test('Home has a row of movies and one of series, and each poster opens its page', async () => {
  await app.open('Home');
  await app.see(row('Continue watching'));
  expect(await app.words()).toContain(
    'Titles you start will wait here at the minute you stopped.',
  );
  expect(await labels(`${row('Series')}//li/a`)).toHaveLength(4);
  const movies = await labels(`${row('Movies')}//li/a`);
  expect(movies).toHaveLength(5);
  await app.takePictures('home');

  await app.press(`${row('Movies')}//li[1]/a`);

  await app.see(`//h1[starts-with("${movies[0]}", .)]`);
});

test('the titles of the rows lead to all movies and all series', async () => {
  for (const name of ['Movies', 'Series']) {
    await app.open('Home');
    await app.press(`//main//a[h2[. = "${name}"]]`);
    await app.see(`//h1[. = "${name}"]`);
  }
});

test('the page of a series has its facts, its story and its episodes', async () => {
  await app.open('Series');
  await app.takePictures('series');
  await app.press('//a[@aria-label = "Northern Lights 2015"]');

  await app.see('//h1[. = "Northern Lights"]');
  const words = await app.words();
  expect(words).toContain('2015 to 2019, 2 seasons, 0 of 14 watched');
  expect(words).toContain('The crew of a small weather station');
  await app.see('//button[. = "Play S1 E1"]');
  expect(await app.lines(`${row('Season 1')}/ol/li[position() < 3]`)).toEqual([
    '1. The First Watch',
    'The new keeper counts the lights alone for the first time, and writes down one more than the book allows.',
    '43 min',
  ]);
  // The fifth has no picture and no minutes yet, and the seventh no description.
  expect(await app.lines(`${row('Season 1')}/ol/li[5]`)).toEqual([
    '5. Thin Ice',
    'The ice is ten centimeters thinner than the chart says.',
  ]);
  expect(await app.lines(`${row('Season 1')}/ol/li[7]`)).toEqual([
    '7. Two Suns',
    '51 min',
  ]);
  expect(await widths(`${row('Season 1')}/ol//img`)).toEqual(Array(7).fill(300));
  await app.takePictures('series-page');

  await scrollTo(10_000);
  await app.takePictures('series-page-end');
  await app.press(SEASONS);
  await app.press(option('Season 2'));
  await app.see('//li[contains(., "Slack Water")]');
});

/** How the rows look. A row stays lighter for the episode that comes next. */
const looks = () => rowsOf(app);

test('the mouse on a row shows its play button, and takes it along when it leaves', async () => {
  await scrollTo(0);
  await app.pointAt('//h1');
  expect(await looks()).toEqual({ button: [], lighter: [], next: [] });

  await app.pointAt(`${row('Season 2')}/ol/li[1]`);

  expect(await looks()).toEqual({ button: ['1'], lighter: ['1'], next: [] });
  await app.takePictures('series-row-mouse');
  await app.pointAt('//h1');
  expect(await looks()).toEqual({ button: [], lighter: [], next: [] });
});

test('the keyboard on a row shows its play button too, but not from the circle', async () => {
  const type = (key: string) => app.page.switchTo().activeElement().sendKeys(key);
  await app.pointAt('//h1');
  await app.press(SEASONS);
  await type(Key.ESCAPE);

  await type(Key.TAB);
  await expect.poll(async () => (await looks()).button).toEqual(['1']);
  await app.takePictures('series-row-keyboard');
  await type(Key.TAB);
  await expect.poll(async () => (await looks()).button).toEqual([]);
  await type(Key.TAB);
  await expect.poll(async () => (await looks()).button).toEqual(['2']);
});

test('the list of seasons opens where it has room', async () => {
  const boxes = () =>
    app.page.executeScript<{ list: DOMRect; page: DOMRect; button: DOMRect }>(
      `const box = (path) => document.querySelector(path).getBoundingClientRect().toJSON();
       return { list: box('[role=listbox]'), page: box('main'), button: box('[role=combobox]') };`,
    );
  await scrollTo(0);
  await app.press(SEASONS);
  expect(await app.lines('//ul[@role = "listbox"]')).toEqual(
    expect.arrayContaining(['Season 1', '8 episodes', 'Season 2', '6 episodes']),
  );
  const under = await boxes();
  expect(under.list.top).toBeGreaterThan(under.button.bottom);
  expect(under.list.bottom).toBeLessThan(under.page.bottom);
  await app.takePictures('series-seasons');
  await app.press(SEASONS);

  // As when the bar of what plays takes the room under it.
  await app.page.executeScript(
    `document.querySelector('main').style.flex = '0 0 ' + arguments[0] + 'px';`,
    under.button.bottom + 40 - under.page.top,
  );
  await app.press(SEASONS);
  const over = await boxes();
  expect(await scrolled()).toBe(0);
  expect(over.list.bottom).toBeLessThan(over.button.top);
  expect(over.list.top).toBeGreaterThan(over.page.top);
  await app.takePicture('series-seasons-over');
  await app.press(SEASONS);
});

test('an episode that TMDB does not know goes by its number', async () => {
  await app.open('Series');
  await app.press('//a[@aria-label = "The Clockmakers 2018"]');

  await app.see(`${row('Season 1')}/ol/li[9][contains(., "Tock")]`);
  expect(await app.lines(`${row('Season 1')}/ol/li[10]`)).toEqual(['Episode 10']);
});

test('an episode is marked as watched, and Continue goes on after it', async () => {
  await app.open('Series');
  await app.press('//a[@aria-label = "Northern Lights 2015"]');

  await app.press('//button[@aria-label = "Snow Blind"]');

  await app.see('//p[contains(., "1 of 14 watched")]');
  // The third comes after the last one that was watched, though the first was skipped.
  await app.see('//button[. = "Continue S1 E3"]');
  // The higher row waits until the mouse leaves the list.
  await app.pointAt('//h1');
  await app.see('//li[@aria-current][contains(., "A Lamp in the Window")]');
  await app.takePictures('series-page-watched');

  await app.open('Home');
  await app.see('//h1[. = "Northern Lights"]');
  expect(await app.words()).toContain('Season 1, episode 3. Not started yet.');
  expect(await widths('//main//section[1]//*[@data-picture]//img')).toEqual([1280]);
  await app.takePictures('home-next-episode');
});

test('a circle that was pressed stays under the mouse, so a second press takes it back', async () => {
  await app.open('Series');
  await app.press('//main//ul//a[starts-with(@aria-label, "Northern Lights")]');
  await app.see('//h1[. = "Northern Lights"]');
  await app.pointAt('//h1');
  const circle = '//ol/li[4]//button[@aria-pressed]';
  const at = () =>
    app.page
      .findElement(By.xpath(circle))
      .getRect()
      .then(({ y }) => Math.round(y));
  // Presses where the mouse is, and does not look for the circle again.
  const press = () => app.page.actions().click().perform();
  const isWatched = async () =>
    (await app.page.findElement(By.xpath(circle)).getAttribute('aria-pressed')) ===
    'true';

  await app.pointAt(circle);
  const before = await at();
  await press();
  await expect.poll(isWatched).toBe(true);
  // The one to go on with is known only when the mark is saved.
  await app.page.sleep(1000);
  expect(await at()).toBe(before);

  await press();
  await expect.poll(isWatched).toBe(false);
  await app.pointAt('//h1');
});

test('a whole series is marked as watched and back again', async () => {
  await app.open('Series');
  await app.press('//a[@aria-label = "Tide Pool 2020"]');
  await app.press('//button[. = "Mark as watched"]');
  await app.see('//dialog[@open][.//h2[. = "Mark the whole series as watched?"]]');
  await app.takePictures('series-mark-question');
  await app.see('//p[contains(., "0 of 3 watched")]');
  await app.press('//dialog[@open]//button[. = "Mark as watched"]');
  await app.see('//p[contains(., "3 of 3 watched")]');
  await app.takePicture('series-page-all-watched');

  await app.press('//main//a[. = "All series"]');
  await app.see('//a[@aria-label = "Tide Pool 2020"][@aria-describedby]');
  await app.takePicture('series-watched');

  await app.press('//a[@aria-label = "Tide Pool 2020"]');
  await app.press('//button[. = "Mark as not watched"]');
  await app.press('//dialog[@open]//button[. = "Mark as not watched"]');
  await app.see('//p[contains(., "0 of 3 watched")]');
});

test('the page of a movie says what it is and how long it takes', async () => {
  await app.open('Movies');
  await app.takePictures('movies');
  await app.press('//a[@aria-label = "Glass Orchard 2021"]');

  await app.see('//h1[. = "Glass Orchard"]');
  expect(await app.words()).toContain('2021, 2 h 1 min');
  expect(await app.words()).toContain('Two sisters inherit an orchard');
  await app.see('//button[. = "Play"]');
  await app.takePictures('movie-page');

  await app.press('//main//a[. = "Wrong title?"]');
  await app.see('//h2[. = "Pick the right title"]');
  await app.press('//button[. = "Search"]');
  await app.see('//ul[@aria-label = "Titles on TMDB"]//li');
  await app.takePictures('wrong-title');
  await app.press('//main//a[. = "Back to Glass Orchard"]');
  await app.see('//button[. = "Play"]');
});

test('a movie of a set leads back to the set, and the set to where Movies was', async () => {
  await app.resize(SMALLEST);
  await app.open('Movies');
  await app.see('//a[@aria-label = "Paper Lantern 3 movies, 1 part missing"]');
  await app.pointAt('//a[@aria-label = "Paper Lantern 3 movies, 1 part missing"]');
  const place = await scrolled();
  expect(place).toBeGreaterThan(0);
  await app.press('//a[@aria-label = "Paper Lantern 3 movies, 1 part missing"]');
  await app.see('//h1[. = "Paper Lantern"]');
  expect(await scrolled()).toBe(0);
  await app.resize(NORMAL);
  await app.takePictures('set');
  await app.resize(SMALLEST);

  await app.press('//a[@aria-label = "Paper Lantern II 2004"]');
  await app.see('//h1[. = "Paper Lantern II"]');
  await app.press('//main//a[. = "Paper Lantern"]');
  await app.see('//h1[. = "Paper Lantern"]');
  await app.press('//main//a[. = "All movies"]');

  await app.see('//h1[. = "Movies"]');
  expect(await scrolled()).toBe(place);
  await app.resize(NORMAL);
});

test('Movies opens at its top from the sidebar', async () => {
  await app.resize(SMALLEST);
  await app.open('Movies');
  await scrollTo(200);
  await app.open('Home');
  await app.open('Movies');

  await app.see('//h1[. = "Movies"]');
  expect(await scrolled()).toBe(0);
  await app.resize(NORMAL);
});

const typed = () =>
  app.page.executeScript<string>('return document.querySelector("search input").value');

test('the search finds movies, sets and series, and is still there on the way back', async () => {
  await app.open('Movies');
  await app.type('//input[@type = "search"]', 'lantern');
  await app.see('//p[@role = "status" and . = "4 titles"]');
  await app.takePictures('search');
  await app.press(`${row('Movies')}//a[starts-with(@aria-label, "Paper Lantern II ")]`);
  await app.press('//main//a[. = "Back to search"]');

  await app.see('//p[@role = "status" and . = "4 titles"]');
  expect(await typed()).toBe('lantern');

  // Another name of the file, and one of a series.
  await app.type('//input[@type = "search"]', 'NÖRTHERN');
  await app.see(`${row('Series')}//a[@aria-label = "Northern Lights 2015"]`);

  await app.type('//input[@type = "search"]', 'nothing like this');
  await app.see(
    '//p[@role = "status" and starts-with(., "None of your titles has “nothing like this” in its name.")]',
  );
  await app.takePictures('search-nothing');

  // The cross leads back to the page before the search.
  await app.press('//button[@aria-label = "Clear the search"]');
  await app.see('//h1[. = "Movies"]');
  expect(await typed()).toBe('');
  await app.takePicture('search-bar');
});

test('the keyboard alone goes to a poster, opens it and comes back to it', async () => {
  const focused = () =>
    app.page.executeScript<string | null>(
      'return document.activeElement.getAttribute("aria-label")',
    );
  const type = (key: string) => app.page.switchTo().activeElement().sendKeys(key);

  await app.open('Series');
  for (let presses = 0; presses < 20; presses += 1) {
    await type(Key.TAB);
    if ((await focused()) === 'The Clockmakers 2018') {
      break;
    }
  }
  expect(await focused()).toBe('The Clockmakers 2018');
  await app.takePictures('keyboard-focus');
  await type(Key.ENTER);
  await app.see('//h1[. = "The Clockmakers"]');

  await app.press('//main//a[. = "All series"]');
  await app.see('//h1[. = "Series"]');
  expect(await focused()).toBe('The Clockmakers 2018');
});

test('Settings fits, also in the smallest window', async () => {
  await app.open('Settings');
  await app.see('//h2[. = "Your folders"]');
  await app.takePictures('settings');
});
