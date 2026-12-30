import { copyFileSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
import { type FakeTmdb, MADE_UP_KEY, startFakeTmdb } from './fakeTmdb';
import { fillInFolders } from './folders';
import { makeMedia } from './madeUpMedia';

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
const data = join(disk.path, 'data');
const posters = join(data, 'posters');
let tmdb: FakeTmdb;
let app: AppWindow;

beforeAll(async () => {
  makeMedia(media);
  tmdb = await startFakeTmdb();
  app = await openAppWindow(data, { tmdb: tmdb.address });
  await fillInFolders(app, media);
  await app.press('//button[. = "Scan my folders"]');
  await app.see('//h1[. = "Your library is ready"]');
});

afterAll(async () => {
  await app?.close();
  await tmdb?.stop();
  disk.remove();
});

async function saveKey(key: string) {
  await app.type('//input[@name = "key"]', key);
  await app.press('//button[. = "Save key"]');
}

type Card = { name: string; hasPoster: boolean };

/**
 * The cards of a list, and whether the window really drew a poster on each. A
 * poster is only loaded once it is near the view, so this scrolls to every one.
 */
const cards = (list: string) =>
  app.page.executeAsyncScript<Card[]>(
    `const [list, done] = arguments;
     const drawn = async (picture) => {
       picture?.scrollIntoView({ block: 'center' });
       for (let tries = 0; picture && !picture.complete && tries < 50; tries += 1) {
         await new Promise((later) => setTimeout(later, 50));
       }
       return picture !== null && picture.naturalWidth === 342;
     };
     (async () => {
       const cards = [];
       for (const card of document.querySelectorAll(list + ' > li')) {
         const name = card.innerText.trim().split('\\n')[0];
         cards.push({ name, hasPoster: await drawn(card.querySelector('img')) });
       }
       document.querySelector('main').scrollTop = 0;
       done(cards);
     })();`,
    list,
  );

/** All cards of the page that is open. The newest come first there, which is tested elsewhere. */
const cardsByName = async () =>
  (await cards('main ul')).sort((one, other) => one.name.localeCompare(other.name));

const withPoster = (...names: string[]): Card[] =>
  names.map((name) => ({ name, hasPoster: true }));
const withoutPoster = (...names: string[]): Card[] =>
  names.map((name) => ({ name, hasPoster: false }));

test('without a key, Home offers to add one and the names of the files show', async () => {
  await app.see('//main//a[. = "Add your TMDB key"]');
  await app.takePicture('tmdb-home-without-key');

  await app.open('Movies');
  await app.see('//li[contains(., "Letters to Nobody")]');
  expect((await cards('main ul')).filter(({ hasPoster }) => hasPoster)).toEqual([]);

  await app.open('Home');
  await app.press('//main//a[. = "Add your TMDB key"]');
  await app.see('//label[. = "Your TMDB key"]');
  await app.takePicture('tmdb-settings-key');
  // Nobody is asked before the viewer has given a key.
  expect(tmdb.asked).toEqual([]);
});

test('a wrong key is refused, and the page says so', async () => {
  await app.open('Settings');
  await saveKey('not-the-right-key');

  expect(await app.text('//form//p[@role = "alert"]')).toBe(
    'TMDB does not accept this key. Check that you copied all of it.',
  );
  await app.takePicture('tmdb-wrong-key');
  await app.open('Home');
  await app.see('//main//a[. = "Add your TMDB key"]');
  expect(tmdb.asked).toHaveLength(1);
});

test('the right key is saved, and Home counts the titles that are asked about', async () => {
  tmdb.holdPictures();
  await app.open('Settings');
  await saveKey(MADE_UP_KEY);
  await app.see('//p[starts-with(., "Your key is saved")]');
  await app.takePicture('tmdb-key-saved');

  await app.open('Home');
  // 13 movies and 4 series.
  expect(await app.text('//main//p[@role = "status"]')).toMatch(
    /^Getting names and pictures: \d+ of 17$/,
  );
  await app.takePicture('tmdb-home-matching');

  tmdb.letPicturesGo();
  await expect.poll(app.words, { timeout: 25_000 }).not.toContain('Getting names');
  await app.see('//main//a[. = "4 things need your help"]');
  await app.takePicture('tmdb-home-matched');
});

test('the movies have their names and posters', async () => {
  await app.open('Movies');
  await app.see('//a[@aria-label = "The Night Bakery 2023"]');

  expect(await cardsByName()).toEqual([
    ...withPoster('A Thousand Kites', 'Copper Tide', 'Foggy Harbor', 'Glass Orchard'),
    ...withoutPoster('Letters to Nobody'),
    ...withPoster('Paper Lantern'),
    // TMDB knows this one, and has no poster of it.
    ...withoutPoster('Quiet Engines'),
    ...withPoster('The Last Ferry', 'The Night Bakery'),
    ...withoutPoster('Twelve Violins'),
    ...withPoster('Under the Marble Bridge'),
  ]);
  await app.takePicture('tmdb-movies');
});

test('a set shows the part that is missing between the others, and not one to come', async () => {
  await app.press('//a[@aria-label = "Paper Lantern 3 movies, 1 part missing"]');
  await app.see('//h1[. = "Paper Lantern"]');

  expect(await cards('main ul')).toEqual(
    withPoster(
      'Paper Lantern',
      'Paper Lantern II',
      'Paper Lantern: The Long Night',
      'Paper Lantern Returns',
    ),
  );
  expect(await app.lines('//li[contains(., "You don’t have this part")]')).toEqual([
    'Paper Lantern: The Long Night',
    '2006',
    'You don’t have this part',
  ]);
  expect(await app.words()).not.toContain('First Light');
  await app.takePicture('tmdb-set');
});

test('a single movie of a set is a set with missing parts', async () => {
  await app.open('Movies');
  await app.press('//a[@aria-label = "Copper Tide 1 movie, 2 parts missing"]');
  await app.see('//h1[. = "Copper Tide"]');

  expect(await cards('main ul')).toEqual(
    withPoster('Copper Tide', 'Copper Tide Rising', 'Copper Tide: The Last Wave'),
  );
  await app.takePicture('tmdb-single-of-set');
});

test('the series have their posters, and the one with enough seasons is taken', async () => {
  await app.open('Series');
  await app.see('//li[contains(., "Northern Lights") and contains(., "2015")]');

  expect(await cardsByName()).toEqual([
    ...withPoster('Northern Lights'),
    ...withoutPoster('Old Riders'),
    ...withPoster('The Clockmakers', 'Tide Pool'),
  ]);
  await app.takePicture('tmdb-series');
});

const HELP_LINK = '//main//a[contains(., "your help")]';

/** Opens the page for help from Home, and one of the titles on it. */
async function openTitleToHelp(name: string) {
  await app.open('Home');
  await app.press(HELP_LINK);
  await app.press(`//main//li//a[contains(., "${name}")]`);
  await app.see(`//h1[. = "${name}"]`);
}

const FOUND = '//ul[@aria-label = "Titles on TMDB"]';
const found = () => cards('ul[aria-label="Titles on TMDB"]');
const says = (words: string) => app.see(`//p[@role = "status" and . = "${words}"]`);

test('the page for help lists what is unsure and what is not found', async () => {
  await app.open('Home');
  await app.press(HELP_LINK);

  expect(await app.lines('//section[h2[. = "3 titles"]]//ul')).toEqual([
    'Letters to NobodyMovie',
    'TMDB has nothing with this name.',
    'Twelve ViolinsMovie',
    'Forgaya is not sure which title on TMDB this is.',
    'Old RidersSeries',
    'TMDB has nothing with this name.',
  ]);
  await app.see('//section[h2[. = "1 file"]]//li[contains(., "no number")]');
  await app.takePicture('tmdb-help');
});

test('picking one of two equal titles answers the question', async () => {
  await openTitleToHelp('Twelve Violins');
  await app.see(`${FOUND}//button[@aria-label = "Twelve Violins 1994"]`);
  expect(await found()).toEqual(withPoster('Twelve Violins', 'Twelve Violins'));
  await app.takePicture('tmdb-pick');

  await app.press(`${FOUND}//button[@aria-label = "Twelve Violins 1996"]`);

  await says('You picked this title.');
  await app.see('//main//a[. = "3 more things need your help"]');
  await app.takePicture('tmdb-picked');
  await app.open('Movies');
  await app.see('//a[@aria-label = "Twelve Violins 1996"]//img');
});

test('a title that was not found is found with other words', async () => {
  await openTitleToHelp('Letters to Nobody');
  await app.see('//p[starts-with(., "TMDB has nothing for these words.")]');
  await app.takePicture('tmdb-not-found');

  await app.type('//main//input[@type = "search"]', 'letters nobody 2017');
  await app.press('//button[. = "Search"]');
  await app.press(`${FOUND}//button[@aria-label = "Letters for Nobody 2017"]`);

  await says('You picked this title.');
  await app.see('//h1[. = "Letters for Nobody"]');
});

test('the name of the file can stay, and then only the file still needs help', async () => {
  await openTitleToHelp('Old Riders');
  await app.press('//button[. = "Keep the name of my file"]');
  await says('You kept the name of your file.');

  await app.press('//main//a[. = "1 more thing needs your help"]');

  await app.see('//section[h2[. = "1 file"]]');
  expect(await app.words()).not.toContain('Old Riders');
});

test('a wrong match is put right', async () => {
  await app.open('Movies');
  await app.press('//a[@aria-label = "The Last Ferry 2019"]');
  await app.press('//main//a[. = "Wrong title?"]');
  await says('Forgaya found this title by its name.');

  await app.press('//button[. = "Search"]');
  await app.press(`${FOUND}//button[@aria-label = "The Last Ferry to Morning 2019"]`);

  await says('You picked this title.');
  await app.see('//h1[. = "The Last Ferry to Morning"]');
  await app.takePicture('tmdb-changed');
  await app.open('Movies');
  await app.see('//a[@aria-label = "The Last Ferry to Morning 2019"]//img');
  const names = (await cards('main ul')).map(({ name }) => name);
  expect(names).not.toContain('The Last Ferry');
});

test('the window shows posters, and no picture beside their folder', async () => {
  const [poster = ''] = readdirSync(posters);
  const outside = join(data, 'outside.png');
  copyFileSync(join(posters, poster), outside);

  const shows = (file: string) =>
    app.page.executeAsyncScript<boolean>(
      `const [file, done] = arguments;
       const picture = new Image();
       picture.onload = () => done(true);
       picture.onerror = () => done(false);
       picture.src = window.__TAURI_INTERNALS__.convertFileSrc(file);`,
      file,
    );

  expect(await shows(join(posters, poster))).toBe(true);
  expect(await shows(outside)).toBe(false);
  expect(await shows(`${posters}/../outside.png`)).toBe(false);
});

test('the key is sent with questions alone, and is not in the saved data', () => {
  const pictures = tmdb.asked.filter((address) => address.startsWith('/t/p/'));
  expect(pictures.length).toBeGreaterThan(10);
  expect(pictures.filter((address) => address.includes(MADE_UP_KEY))).toEqual([]);
  // One of each kind, in the size that the app shows it in.
  expect(pictures).toContain('/t/p/w500/bakery-1.png');
  expect(pictures).toContain('/t/p/w1280/mountains-1.png');
  expect(pictures).toContain('/t/p/w300/mountains-7.png');

  const saved = readdirSync(data, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => readFileSync(join(entry.parentPath, entry.name), 'latin1'));
  expect(saved.some((content) => content.includes('The Last Ferry to Morning'))).toBe(
    true,
  );
  expect(saved.some((content) => content.includes(MADE_UP_KEY))).toBe(false);
});

test('About shows the logo of TMDB and the words it asks for', async () => {
  await app.open('Settings');
  const logo = await app.see('//section[h2[. = "About"]]//img[@alt = "TMDB"]');
  await app.page.executeScript('arguments[0].scrollIntoView()', logo);

  await expect
    .poll(() =>
      app.page.executeScript(
        'return arguments[0].complete && arguments[0].naturalWidth',
        logo,
      ),
    )
    .toBeGreaterThan(0);
  await app.see(
    '//section[h2[. = "About"]]//p[. = "This application uses TMDB and the TMDB APIs but is not endorsed, certified, or otherwise approved by TMDB."]',
  );
  await app.takePicture('tmdb-about');
});

const MATCHED = [
  ...withPoster('A Thousand Kites', 'Copper Tide', 'Foggy Harbor', 'Glass Orchard'),
  ...withPoster('Letters for Nobody', 'Paper Lantern'),
  ...withoutPoster('Quiet Engines'),
  ...withPoster('The Last Ferry to Morning', 'The Night Bakery', 'Twelve Violins'),
  ...withPoster('Under the Marble Bridge'),
];

test('About leads to the licenses of what Forgaya is made with', async () => {
  await app.open('Settings');
  await app.press('//a[. = "Licenses of the parts in Forgaya"]');

  await app.see(
    '//main//p[contains(., "SIL OPEN FONT LICENSE") and contains(., "tauri 2")]',
  );
  await app.takePicture('settings-licenses');
  await app.press('//main//a[. = "Settings"]');
  await app.see('//h1[. = "Settings"]');
});

test('after a restart without TMDB, the names and posters still show', async () => {
  await app.close();
  const { address } = tmdb;
  await tmdb.stop();

  app = await openAppWindow(data, { tmdb: address });

  await app.open('Movies');
  await app.see('//a[@aria-label = "The Night Bakery 2023"]');
  expect(await cardsByName()).toEqual(MATCHED);
  await app.takePicture('tmdb-movies-offline');
});

test('removing the key removes the names and posters, and the next key brings them back', async () => {
  // The key of a test is kept in memory, so the restart has removed it.
  tmdb = await startFakeTmdb(Number(new URL(tmdb.address).port));
  await app.open('Settings');
  await saveKey(MADE_UP_KEY);
  await app.press('//button[. = "Remove key"]');
  await app.see('//p[starts-with(., "The names and posters from TMDB go too")]');
  await app.takePicture('tmdb-remove-key');
  await app.press('//button[. = "Remove it"]');
  await app.see('//label[. = "Your TMDB key"]');

  expect(readdirSync(posters)).toEqual([]);
  await app.open('Movies');
  await app.see('//li[contains(., "Letters to Nobody")]');
  const names = await cards('main ul');
  expect(names.filter(({ hasPoster }) => hasPoster)).toEqual([]);
  expect(names.map(({ name }) => name)).toContain('The Last Ferry');

  await app.open('Settings');
  await saveKey(MADE_UP_KEY);
  await app.see('//p[starts-with(., "Your key is saved")]');
  await app.open('Movies');
  await expect.poll(cardsByName, { timeout: 25_000 }).toEqual(MATCHED);
});
