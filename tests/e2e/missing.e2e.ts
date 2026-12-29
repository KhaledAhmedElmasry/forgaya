import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
import { type FakeTmdb, startFakeTmdb } from './fakeTmdb';
import { fillInFolders, getNames } from './folders';

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
let tmdb: FakeTmdb;
let app: AppWindow;

/** One movie, and a series with holes: two episodes of season 1, and all of season 2. */
const FILES = [
  'Films/Glass Orchard (2021).mkv',
  ...['S01E01', 'S01E03', 'S01E04', 'S03E01', 'S03E02'].map(
    (episode) => `Shows/Night Ferry Radio (2016)/Night Ferry Radio ${episode}.mkv`,
  ),
];

beforeAll(async () => {
  for (const file of FILES) {
    const path = join(media, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, '');
  }
  tmdb = await startFakeTmdb();
  app = await openAppWindow(join(disk.path, 'data'), { tmdb: tmdb.address });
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

/** The words of every row of an episode that is not there. */
const missing = () =>
  app.page.executeScript<string[]>(
    `return [...document.querySelectorAll('section li')]
       .map((row) => row.innerText.replace(/\\s+/g, ' ').trim())
       .filter((words) => words.endsWith('You don’t have it'));`,
  );

test('the card and the page of a series say what is missing', async () => {
  await app.open('Series');
  await app.press('//a[@aria-label = "Night Ferry Radio 2016, 1 season missing"]');

  await app.see('//p[contains(., "1 season and 2 episodes missing")]');
  expect(await missing()).toEqual([
    '2 Dead Calm You don’t have it',
    '5 Sign Off You don’t have it',
  ]);
  await app.takePictures('missing-episodes');
});

test('a season that is missing can be looked at', async () => {
  await app.press('//button[@role = "combobox"]');
  await app.see('//li[@role = "option" and . = "Season 2, you don’t have it"]');
  await app.takePicture('missing-seasons');

  await app.press('//li[@role = "option" and starts-with(., "Season 2")]');
  await app.see('//p[. = "You don’t have this season."]');
  expect(await missing()).toHaveLength(3);
  await app.takePicture('missing-season');
});
