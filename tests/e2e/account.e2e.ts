import { readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import {
  type AppWindow,
  makeTestFolder,
  NORMAL,
  openAppWindow,
  SMALLEST,
} from './appWindow';
import { testBrowser } from './browser';
import { type FakeTmdb, MADE_UP_KEY, startFakeTmdb } from './fakeTmdb';
import { type FakeTrackIt, startFakeTrackIt } from './fakeTrackIt';
import { fillInFolders, getNames } from './folders';
import { makeMedia } from './madeUpMedia';
import { isRunning, pressClose, untilEnded } from './processes';
import { closeAllIn, makeVideo, missingForPlaying, vlcToOpen, vlcWith } from './vlc';

const EMAIL = 'viewer@example.com';
const OTHER = 'other@example.com';
const PASSWORD = 'madeup1234';

/** Films of madeUpMedia.ts, with their numbers in madeUpTmdb.ts. */
const KITES = 101;
const HARBOR = 105;
const ORCHARD = 106;
const ENGINES = 112;
const FERRY = 113;
const FERRY_TO_MORNING = 114;
const BRIDGE = 118;
const TIDE_POOL = 204;

const KITES_FILE = 'Films/A Thousand Kites (2014).mkv';

const missing = missingForPlaying();
if (missing !== null) {
  console.warn(`The test of a video that plays is left out, because ${missing}.`);
}

const disk = makeTestFolder();
const media = join(disk.path, 'Media');
const data = join(disk.path, 'data');
const browser = testBrowser(disk.path);
/** Every sign-in that TrackIt gave, to look for them where they must not be. */
const signIns = new Set<string>();
let tmdb: FakeTmdb;
let trackit: FakeTrackIt;
let app: AppWindow;

beforeAll(async () => {
  makeMedia(media);
  if (missing === null) {
    makeVideo(join(media, KITES_FILE), 100);
  }
  tmdb = await startFakeTmdb();
  trackit = await startFakeTrackIt();
  trackit.addAccount(EMAIL, PASSWORD, false);
  trackit.addAccount(OTHER, PASSWORD);
  app = await openAppWindow(data, {
    tmdb: tmdb.address,
    trackit: trackit.address,
    browser: browser.file,
    vlc: missing === null ? vlcToOpen(disk.path) : undefined,
  });
  await fillInFolders(app, media);
  await app.press('//button[. = "Scan my folders"]');
  await app.see('//h1[. = "Your library is ready"]');
  await getNames(app);
}, 120_000);

afterAll(async () => {
  closeAllIn(disk.path);
  await app?.close();
  await tmdb?.stop();
  await trackit?.stop();
  disk.remove();
});

/** Longer than the few marks that become one sync, and than one call. */
const SOON = { timeout: 15_000, interval: 200 };

const QUESTION = '//dialog[.//h2[. = "Your recovery codes are not saved yet"]]';
const CARD = '//section[h2[. = "Trackema account"]]';
const SYNCED = `${CARD}//p[. = "Everything is the same on both. Last checked just now."]`;
const press = (name: string) => app.press(`${CARD}//button[. = "${name}"]`);
const account = () => trackit.account(EMAIL);

/** Both sizes, with the whole section in view. */
async function takePictures(name: string) {
  for (const [size, file] of [
    [SMALLEST, `${name}-small`],
    [NORMAL, name],
  ] as const) {
    await app.resize(size);
    const section = await app.see(CARD);
    await app.page.executeScript(
      'arguments[0].scrollIntoView({ block: "center" })',
      section,
    );
    await app.takePicture(file);
  }
}

/** Presses the button, and goes where the browser goes with this person logged in there. */
async function signIn(who: string | 'refuses') {
  trackit.inBrowser(who);
  await app.open('Settings');
  await press('Log in with Trackema');
  return browser.follow();
}

async function signOut() {
  await app.open('Settings');
  await press('Log out');
  await app.see(`${CARD}//p[starts-with(., "What you watched stays on this computer")]`);
  await takePictures('account-sign-out');
  await press('Log out');
  await app.see(`${CARD}//button[. = "Log in with Trackema"]`);
}

/**
 * Asks for a sync, and waits until TrackIt was asked. It can still be on its way after
 * that, so what comes of it has to be waited for.
 */
async function syncNow() {
  await app.open('Settings');
  const before = trackit.asked.length;
  await press('Check now');
  await expect.poll(() => trackit.asked.length, SOON).toBeGreaterThan(before);
  await app.see(SYNCED);
}

async function openTitle(shelf: 'Movies' | 'Series', card: string) {
  await app.open(shelf);
  await app.press(`//main//a[@aria-label = "${card}"]`);
  await app.see('//main//a[. = "Wrong title?"]');
}

const MARK = '//main//button[. = "Mark as watched"]';
const UNMARK = '//main//button[. = "Mark as not watched"]';

test('without an account nothing is sent, and Settings offers one', async () => {
  await openTitle('Movies', 'Quiet Engines 1987');
  await app.press(MARK);
  await app.see(UNMARK);

  await app.open('Settings');
  await app.see(`${CARD}//p[contains(., "Without an account, everything stays")]`);
  await takePictures('account-signed-out');

  expect(trackit.asked).toEqual([]);
});

test('while the browser is open it waits, and the viewer can give that up', async () => {
  trackit.inBrowser(null);
  await press('Log in with Trackema');
  // Nobody is logged in there yet, so the website asks.
  expect((await browser.follow()).pathname).toBe('/connect');
  await app.see(`${CARD}//button[. = "Waiting for your browser…"]`);
  await takePictures('account-waiting');

  await press('Cancel');
  await app.see(`${CARD}//button[. = "Log in with Trackema"]`);

  const refused = await signIn('refuses');
  expect(refused.pathname + refused.search).toBe('/connect/done?problem=1');
  await app.see(`${CARD}//button[. = "Log in with Trackema"]`);
  expect(account().signIns()).toEqual([]);
});

test('logged in on the website already, one press is all', async () => {
  const end = await signIn(EMAIL);

  expect(end.pathname + end.search).toBe('/connect/done');
  await app.see(`${CARD}//span[. = "${EMAIL}"]`);
});

test('what was watched before there was an account is in it', async () => {
  await expect.poll(() => account().isWatched('movie', ENGINES), SOON).toBe(true);

  expect(account().find('movie', ENGINES)).toMatchObject({ title: 'Quiet Engines' });
  // A title that only sits in a folder is not sent.
  expect(account().titles()).toEqual(['Quiet Engines']);
  await app.see(SYNCED);
});

test('the reminder to confirm the email goes away once that is done', async () => {
  await app.see(`${CARD}//p[contains(., "7 days")]`);
  await takePictures('account-not-confirmed');

  account().confirmEmail();
  await syncNow();

  await expect.poll(app.words, SOON).not.toContain('7 days');
  await takePictures('account-signed-in');
});

test('new codes come for the password, and the old ones end', async () => {
  const old = account().recoveryCodes();
  await press('Generate new codes');
  await app.type(`${CARD}//input[@name = "password"]`, 'madeup9999');
  await press('Generate them');
  await app.see(`${CARD}//p[starts-with(., "This is not your Trackema password.")]`);
  await takePictures('account-new-codes');

  trackit.trouble('noSync');
  await app.type(`${CARD}//input[@name = "password"]`, PASSWORD);
  await press('Generate them');
  await app.see(
    `${CARD}//p[starts-with(., "Trackema can not generate new codes from here")]`,
  );
  expect(account().recoveryCodes()).toEqual(old);

  trackit.trouble(null);
  await press('Generate them');
  await app.see(`${CARD}//h3[. = "Your recovery codes"]`);
  const codes = await app.lines(`${CARD}//ul`);
  expect(codes).toEqual(account().recoveryCodes());
  expect(codes).not.toEqual(old);
  await takePictures('account-codes');
  await app.open('Home');
  await app.open('Settings');
  expect(await app.lines(`${CARD}//ul`)).toEqual(codes);

  // The X of the window, while nobody has saved them.
  await app.open('Home');
  pressClose(app.program);
  expect(await app.lines(`${QUESTION}//ul`)).toEqual(codes);
  await app.takePictures('account-close-question');
  await app.press(`${QUESTION}//button[. = "Go back"]`);
  await app.open('Settings');
  expect(isRunning(app.program)).toBe(true);

  await press('Copy the codes');
  await app.see(`${CARD}//p[@role = "status" and starts-with(., "The codes are ")]`);
  await press('I saved them');
  await app.see(`${CARD}//span[. = "${EMAIL}"]`);
  expect(await app.words()).not.toContain(codes[0]);
});

test('a mark made here is soon in the account, and so is taking it away', async () => {
  await openTitle('Movies', 'Under the Marble Bridge 2012');
  await app.press(MARK);
  await expect.poll(() => account().isWatched('movie', BRIDGE), SOON).toBe(true);

  await app.press(UNMARK);
  await expect.poll(() => account().isWatched('movie', BRIDGE), SOON).toBe(false);

  await openTitle('Series', 'Tide Pool 2020');
  await app.press(MARK);
  await app.press('//dialog//button[. = "Mark as watched"]');
  const isWatched = (episode: number) =>
    account().isWatched('tv', TIDE_POOL, { season: 1, episode });
  await expect.poll(() => [1, 2, 3].every(isWatched), SOON).toBe(true);
});

test('a corrected title takes the wrong one out of the account', async () => {
  await openTitle('Movies', 'The Last Ferry 2019');
  await app.press(MARK);
  await expect.poll(() => account().isWatched('movie', FERRY), SOON).toBe(true);

  await app.press('//main//a[. = "Wrong title?"]');
  await app.press('//button[. = "Search"]');
  await app.press('//button[@aria-label = "The Last Ferry to Morning 2019"]');
  await app.see('//h1[. = "The Last Ferry to Morning"]');

  await expect
    .poll(() => account().isWatched('movie', FERRY_TO_MORNING), SOON)
    .toBe(true);
  expect(account().find('movie', FERRY)).toBeUndefined();
});

test('a mark made on the website comes here, and so does taking it away', async () => {
  const orchard = { mediaType: 'movie', tmdbId: ORCHARD } as const;
  account().setWatched(orchard, true);
  account().setWatched({ mediaType: 'tv', tmdbId: TIDE_POOL }, false, {
    season: 1,
    episode: 2,
  });
  await syncNow();

  await openTitle('Movies', 'Glass Orchard 2021');
  await app.see(UNMARK);
  await openTitle('Series', 'Tide Pool 2020');
  await app.see('//p[contains(., "2 of 3 watched")]');

  // This time the page is open, and shows it by itself.
  await openTitle('Movies', 'Glass Orchard 2021');
  account().setWatched(orchard, false);
  // Asked without a button, as the app does by itself every few minutes.
  await app.page.executeScript('window.stays = true');
  await app.page.executeAsyncScript(
    `const done = arguments[0];
     window.__TAURI_INTERNALS__.invoke('sync_now').then(() => done(), done);`,
  );
  await expect.poll(app.words, SOON).toContain('Mark as watched');
  expect(await app.page.executeScript('return window.stays')).toBe(true);
});

test.skipIf(missing !== null)(
  'the minute of a video is in the account while it plays and after it',
  async () => {
    await openTitle('Movies', 'A Thousand Kites 2014');
    await app.press('//main//button[. = "Play"]');
    const viewer = await vlcWith(join(media, KITES_FILE));
    await viewer.goTo(20);

    // It goes there once a minute, and nobody has closed VLC yet.
    await viewer.pause();
    await expect
      .poll(() => account().place('movie', KITES)?.seconds, {
        timeout: 80_000,
        interval: 500,
      })
      .toBeGreaterThanOrEqual(20);
    expect(account().state('movie', KITES)).toBe('currentlyWatching');

    await viewer.goTo(50);
    // Forgaya looks twice a second, and has to see it before VLC is gone.
    await app.see(
      '//section[@aria-label = "Playing in VLC"]//span[starts-with(., "0:5")]',
    );
    const { time } = await viewer.status();
    await viewer.close();
    await expect
      .poll(() => account().place('movie', KITES)?.seconds, SOON)
      .toBeGreaterThanOrEqual(time - 1);
    expect(account().place('movie', KITES)?.length).toBe(100);
    expect(account().isWatched('movie', KITES)).toBe(false);
  },
  120_000,
);

test('without TrackIt everything works, and what was missed is sent later', async () => {
  await trackit.goDown();
  await openTitle('Movies', 'Foggy Harbor 2008');
  await app.press(MARK);
  await app.see(UNMARK);

  await app.open('Settings');
  await press('Check now');
  await app.see(`${CARD}//p[starts-with(., "Trackema can not be reached.")]`);
  await takePictures('account-unreachable');
  await app.open('Movies');
  await app.see('//a[@aria-label = "The Night Bakery 2023"]');
  expect(await app.words()).not.toContain('Trackema');

  await trackit.comeBack();
  await syncNow();
  await expect.poll(() => account().isWatched('movie', HARBOR), SOON).toBe(true);
});

test('a database that is away signs nobody out', async () => {
  trackit.trouble('database');
  await app.open('Settings');
  await press('Check now');
  await app.see(`${CARD}//p[contains(., "Forgaya tries again by itself.")]`);
  await app.see(`${CARD}//span[. = "${EMAIL}"]`);

  trackit.trouble('noSync');
  await press('Check now');
  await app.see(`${CARD}//p[starts-with(., "Trackema is not ready for Forgaya yet.")]`);
  await takePictures('account-not-ready');

  trackit.trouble(null);
  await syncNow();
});

test('a sign-in that ended asks to log in again, and the marks stay', async () => {
  rememberSignIns();
  account().endSignIns();
  await app.open('Settings');
  await press('Check now');
  await app.see(`${CARD}//p[starts-with(., "Trackema ended your login.")]`);
  await takePictures('account-ended');
  await openTitle('Movies', 'Foggy Harbor 2008');
  await app.see(UNMARK);

  await app.open('Settings');
  await signIn(EMAIL);

  // The same account as before, so there is nothing to ask.
  await app.see(SYNCED);
});

test('signing out ends the sign-in there too, and keeps the marks here', async () => {
  rememberSignIns();
  expect(account().signIns()).toHaveLength(1);
  await signOut();
  await takePictures('account-signed-out-again');

  await expect.poll(() => account().signIns(), SOON).toEqual([]);
  await openTitle('Movies', 'Foggy Harbor 2008');
  await app.see(UNMARK);
});

test('another account is asked about first, and gets only what comes after', async () => {
  const other = trackit.account(OTHER);
  other.setWatched({ mediaType: 'movie', tmdbId: ORCHARD }, true);
  const before = trackit.asked.length;
  await signIn(OTHER);

  await app.see(`${CARD}//button[. = "Add what I watched on this PC"]`);
  const words = await app.text(CARD);
  expect(words).toContain(EMAIL);
  expect(words).toContain(OTHER);
  await takePictures('account-joining');
  // Nothing goes there before the viewer has answered.
  expect(trackit.asked.slice(before).flatMap(({ changes }) => changes)).toEqual([]);

  await press('Only from now on');
  await app.see(SYNCED);
  expect(other.titles()).toEqual([`movie ${ORCHARD}`]);

  await openTitle('Movies', 'Glass Orchard 2021');
  await app.see(UNMARK);
  await openTitle('Movies', 'Under the Marble Bridge 2012');
  await app.press(MARK);
  await expect.poll(() => other.isWatched('movie', BRIDGE), SOON).toBe(true);
  expect(other.isWatched('movie', HARBOR)).toBe(false);
  // The first account is left alone.
  expect(account().isWatched('movie', BRIDGE)).toBe(false);
  rememberSignIns();
});

test('the other answer adds everything of this computer', async () => {
  await signOut();
  await signIn(EMAIL);
  await press('Add what I watched on this PC');

  await app.see(SYNCED);
  await expect.poll(() => account().isWatched('movie', BRIDGE), SOON).toBe(true);
  expect(account().isWatched('movie', ORCHARD)).toBe(true);
  rememberSignIns();
});

test('passwords, sign-ins, the key and the files are in none of the wrong places', () => {
  const saved = readdirSync(data, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => readFileSync(join(entry.parentPath, entry.name), 'latin1'));
  expect(signIns.size).toBeGreaterThan(2);
  for (const secret of [PASSWORD, ...signIns]) {
    expect(saved.some((content) => content.includes(secret))).toBe(false);
  }

  const sent = JSON.stringify(trackit.asked);
  expect(sent).toContain('Quiet Engines');
  expect(sent).not.toContain(MADE_UP_KEY);
  expect(sent).not.toContain(disk.path);
  expect(sent).not.toContain('.mkv');
});

test('closing anyway closes, and then the codes are gone', async () => {
  await app.open('Settings');
  await press('Generate new codes');
  await app.type(`${CARD}//input[@name = "password"]`, PASSWORD);
  await press('Generate them');
  await app.see(`${CARD}//h3[. = "Your recovery codes"]`);

  pressClose(app.program);
  const close = await app.see(`${QUESTION}//button[. = "Close anyway"]`);
  // A moment later, or the window is gone before it can say that this was pressed.
  await app.page.executeScript('setTimeout(() => arguments[0].click(), 100)', close);

  expect(await untilEnded(app.program)).toBe(true);
});

function rememberSignIns() {
  for (const email of [EMAIL, OTHER]) {
    for (const { value } of trackit.account(email).signIns()) {
      signIns.add(value);
    }
  }
}
