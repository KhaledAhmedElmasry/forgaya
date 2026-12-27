import { renameSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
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

test('a series opens to show its episodes, and zipped seasons say so', async () => {
  await app.open('Series');

  await app.press('//button[contains(., "Northern Lights")]');
  await app.press('//button[contains(., "Old Riders")]');

  expect(await app.lines('//section[h2[. = "Season 2"]][ol]')).toEqual([
    'Season 2',
    ...['1', '2', '3', '4', '5', '6'],
  ]);
  expect(await app.words()).toContain('Unzip it to watch it here.');
  await app.takePicture('series-found');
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
  await app.takePicture('drive-missing');
});
