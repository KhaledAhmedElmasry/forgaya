import { renameSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { By } from 'selenium-webdriver';
import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  type AppWindow,
  makeTestFolder,
  NORMAL,
  openAppWindow,
  SMALLEST,
} from './appWindow';
import { fillInFolders } from './folders';
import { makeMedia } from './madeUpMedia';

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
const data = join(disk.path, 'data');
let app: AppWindow;

beforeAll(async () => {
  makeMedia(media);
  app = await openAppWindow(data);
});

afterAll(async () => {
  await app?.close();
  disk.remove();
});

test('choosing the folders in the window finds the library on the disk', async () => {
  await fillInFolders(app, media);
  await app.takePicture('folders');
  await app.press('//button[. = "Scan my folders"]');

  await app.see('//h1[. = "Your library is ready"]');
  expect(await app.words()).toContain('13 movies and 4 series');
  await app.takePicture('home-ready');
});

test('a set is one card that opens to show its movies', async () => {
  await app.open('Movies');
  await app.see('//li[contains(., "Copper Tide") and contains(., "1999")]');
  expect(await app.words()).not.toContain('Paper Lantern Returns');
  await app.takePicture('movies-found');

  await app.press('//a[contains(., "Paper Lantern")]');

  await app.see('//li[contains(., "Paper Lantern Returns") and contains(., "2009")]');
  await app.takePicture('movie-set');
});

test('a series opens to show the episodes of the season that is chosen', async () => {
  await app.open('Series');
  await app.press('//a[starts-with(@aria-label, "Northern Lights")]');
  await app.see('//section[@aria-label = "Season 1"]//li[8]');

  await app.press('//button[@role = "combobox" and . = "Season 1"]');
  await app.press('//li[@role = "option" and starts-with(., "Season 2")]');

  await app.see('//section[@aria-label = "Season 2"]//li[6]');
  const names = [1, 2, 3, 4, 5, 6].map((n) => `Episode ${n}`);
  expect(await app.lines('//section[@aria-label = "Season 2"]/ol')).toEqual(names);
  await app.takePicture('series-found');
});

test('a series that is still zipped says so, and has nothing to play', async () => {
  await app.open('Series');
  await app.press('//a[@aria-label = "Old Riders 2008"]');

  await app.see('//h1[. = "Old Riders"]');
  expect(await app.words()).toContain(
    'This season is in a zip file. Unzip it to watch it here.',
  );
  expect(await app.words()).not.toContain('Play');
  await app.takePicture('series-zipped');
});

test('a file that no rule could place is on the page for help', async () => {
  await app.open('Home');
  await app.press('//main//a[. = "1 thing needs your help"]');

  await app.see('//h1[. = "Needs your help"]');
  expect(await app.lines('//section[h2[. = "1 file"]]//li')).toEqual([
    join('The Clockmakers', 'S01', 'a scene with no number.mp4'),
    'Its name has no episode number.',
  ]);
  await app.takePicture('unclear-file');
});

test('Settings finds what changed on the disk', async () => {
  await app.open('Settings');
  writeFileSync(join(media, 'Films/Winter Compass (2024).mkv'), '');
  rmSync(join(media, 'Films/Quiet Engines (1987).avi'));

  await app.press('//button[. = "Scan again"]');

  await app.see('//p[starts-with(., "1 file added, 0 changed, 1 removed.")]');
  await app.takePicture('settings-found');
  await app.open('Movies');
  await app.see('//li[contains(., "Winter Compass")]');
  expect(await app.words()).not.toContain('Quiet Engines');
});

test('after a restart without the drive, the library is still there', async () => {
  await app.close();
  renameSync(media, `${media} unplugged`);

  app = await openAppWindow(data);

  await app.see('//h1[. = "Your library is ready"]');
  expect(await app.text('//p[@role = "alert"]')).toContain(
    `${join(media, 'Films')} is not there.`,
  );
  await app.open('Movies');
  await app.see('//li[contains(., "Winter Compass")]');
  // All of its words can be read, also in the smallest window.
  for (const size of [NORMAL, SMALLEST]) {
    await app.resize(size);
    const notice = await app.page.findElement(By.xpath('//main//p[@role = "alert"]'));
    const bar = await app.page.findElement(By.css('search'));
    const [words, search] = [await notice.getRect(), await bar.getRect()];
    const isBeside = words.x >= search.x + search.width;
    expect(isBeside || words.y >= search.y + search.height).toBe(true);
  }
  await app.resize(NORMAL);
  await app.takePicture('drive-missing');
});
