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

const UNIVERSE = `
# Coast Stories
2015 Northern Lights
2016 Night Ferry Radio
2018 The Clockmakers
2020 Tide Pool
2030 Not Made Yet
`;

/** One movie, a series of the same story world, and a series with holes: two episodes of season 1, and all of season 2. */
const FILES = [
  'Films/Glass Orchard (2021).mkv',
  'Shows/Tide Pool (2020)/Tide Pool S01E01.mkv',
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
  app = await openAppWindow(join(disk.path, 'data'), {
    tmdb: tmdb.address,
    universes: UNIVERSE,
  });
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
    `return [...document.querySelectorAll('section ol li')]
       .map((row) => row.innerText.replace(/\\s+/g, ' ').trim())
       .filter((words) => words.endsWith('You don’t have it'));`,
  );

test('the card and the page of a series say what is missing', async () => {
  await app.open('Series');
  await app.press('//a[@aria-label = "Night Ferry Radio 2016, 1 season missing"]');

  await app.see('//p[contains(., "1 season and 2 episodes missing")]');
  expect(await missing()).toEqual([
    '2. Dead Calm You don’t have it',
    '5. Sign Off You don’t have it',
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

test('the other series of the same story world are on the page, with their posters', async () => {
  const part = '//section[.//h2[. = "In the same universe"]]';
  await app.see(`${part}//p[. = "Coast Stories: you have 2 of 4 series"]`);
  expect(await app.lines(`${part}//ul`)).toEqual([
    ...['Northern Lights', '2015', 'You don’t have it'],
    ...['The Clockmakers', '2018', 'You don’t have it'],
    ...['Tide Pool', '2020'],
  ]);
  const posters = await app.page.executeScript<number[]>(
    `const part = [...document.querySelectorAll('section')].at(-1);
     part.scrollIntoView({ block: 'end' });
     return [...part.querySelectorAll('img')].map((poster) => poster.naturalWidth);`,
  );
  expect(posters).toHaveLength(3);
  expect(Math.min(...posters)).toBeGreaterThan(0);
  await app.takePictures('missing-universe');

  await app.press(`${part}//a[starts-with(@aria-label, "Tide Pool")]`);
  await app.see('//h1[. = "Tide Pool"]');
  await app.see(`${part}//a[starts-with(@aria-label, "Night Ferry Radio")]`);
});
