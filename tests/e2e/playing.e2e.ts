import { spawn } from 'node:child_process';
import { rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { By } from 'selenium-webdriver';
import { afterAll, afterEach, beforeAll, describe, expect, test } from 'vitest';
import {
  type AppWindow,
  environment,
  makeTestFolder,
  NORMAL,
  openAppWindow,
  PROGRAM,
  SMALLEST,
} from './appWindow';
import { type FakeTmdb, startFakeTmdb } from './fakeTmdb';
import { fillInFolders, getNames, rowsOf } from './folders';
import { makeMedia } from './madeUpMedia';
import { hasWindow, isRunning, type Program, pressClose, untilEnded } from './processes';
import {
  closeAllIn,
  makeVideo,
  makeVideoWithoutLength,
  missingForPlaying,
  type OpenVlc,
  openIn,
  playing,
  vlcToOpen,
  vlcWith,
} from './vlc';

const KITES = 'Films/A Thousand Kites (2014).mkv';
const HARBOR = 'Films/Foggy Harbor (2008) [1080p]/Foggy.Harbor.2008.1080p.BluRay.mp4';
const HARBOR_SMALL = 'Films/Foggy Harbor (2008) 720p.mkv';
const ORCHARD = 'Films/Glass Orchard (2021)/Glass Orchard (2021).mkv';
const ORCHARD_WORDS = 'Films/Glass Orchard (2021)/Subs/English.srt';
const BAKERY = 'Films/The Night Bakery (2023)/The Night Bakery (2023) 2160p.mkv';
const DAMAGED = 'Films/Twelve Violins (1995)/Twelve Violins (1995).mkv';
const REMOVED = 'Films/Under the Marble Bridge (2012).mkv';
const TICK = 'Shows/The Clockmakers/S01/1x01 The Clockmakers.mp4';
const TICK_SMALL = 'Shows/The Clockmakers/S01/1x01 The Clockmakers 480p.mp4';
const lights = (episode: number) =>
  `Shows/Northern Lights/Season 1/Northern.Lights.S01E0${episode}.mkv`;

const LENGTHS: Record<string, number> = {
  [KITES]: 100,
  [HARBOR]: 120,
  [HARBOR_SMALL]: 120,
  [ORCHARD]: 100,
  [BAKERY]: 100,
  [REMOVED]: 10,
  [TICK]: 60,
  [TICK_SMALL]: 60,
  [lights(1)]: 20,
  [lights(2)]: 60,
  [lights(3)]: 60,
};

const missing = missingForPlaying();
if (missing !== null) {
  console.warn(`The tests of playing are left out, because ${missing}.`);
}

/**
 * VLC began there. Right after it opens it can say a moment before the second that it was
 * given, such as 59.99, so it gets three seconds to be there. From the start it would not be.
 */
const goesOnAt = (viewer: OpenVlc, second: number) =>
  expect
    .poll(async () => (await viewer.status()).time, { interval: 100, timeout: 3000 })
    .toBeGreaterThanOrEqual(second);

describe.skipIf(missing !== null)('playing in the real VLC', () => {
  const disk = makeTestFolder();
  const media = join(disk.path, 'Media');
  const data = join(disk.path, 'data');
  const at = (file: string) => join(media, file);
  let vlc: string;
  let tmdb: FakeTmdb;
  let app: AppWindow;
  const open = () => openAppWindow(data, { tmdb: tmdb.address, vlc });

  beforeAll(async () => {
    makeMedia(media);
    for (const [file, seconds] of Object.entries(LENGTHS)) {
      makeVideo(at(file), seconds);
    }
    rmSync(at('Films/Twelve Violins (1995).mp4'));
    makeVideoWithoutLength(at(DAMAGED));
    writeFileSync(at(ORCHARD_WORDS), '1\n00:00:01,000 --> 00:01:30,000\nGlass.\n');

    vlc = vlcToOpen(disk.path);
    tmdb = await startFakeTmdb();
    app = await open();
    await fillInFolders(app, media);
    await app.press('//button[. = "Scan my folders"]');
    await app.see('//h1[. = "Your library is ready"]');
    await getNames(app);
  }, 120_000);

  afterAll(async () => {
    closeAllIn(disk.path);
    await app?.close();
    await tmdb?.stop();
    disk.remove();
  });

  // What a failed test left open would make the ones after it fail too.
  afterEach(async () => {
    closeAllIn(disk.path);
    await app.page.executeScript(
      `for (const dialog of document.querySelectorAll('dialog')) { dialog.close(); }`,
    );
  });

  const BAR = '//section[@aria-label = "Playing in VLC"]';
  const PLAY = '//main//button[. = "Play"]';
  const CONTINUE = '//main//button[. = "Continue"]';

  const openPage = async (shelf: 'Movies' | 'Series', card: string) => {
    await app.open(shelf);
    await app.press(`//main//a[@aria-label = "${card}"]`);
    await app.see('//main//a[. = "Wrong title?" or . = "Needs your help"]');
  };
  const isShown = () => hasWindow(app.program);
  /**
   * The second that the bar shows. Only its time is read, because the words of the whole
   * bar can run together, and then `E2` and `0:21` look like `20:21`.
   */
  const shownSecond = async () => {
    const words = await app.text(`${BAR}//span[contains(., " of ")]`);
    const [, minutes, seconds] = /(\d+):(\d\d) of/.exec(words) ?? [];
    return Number(minutes) * 60 + Number(seconds);
  };
  const untilBarIsGone = () =>
    expect.poll(() => app.page.executeScript(BAR_COUNT), { timeout: 10_000 }).toBe(0);
  const BAR_COUNT = `return document.querySelectorAll('[aria-label="Playing in VLC"]').length`;
  /** The second that a page says, as in `You stopped at 0:41.` */
  const secondIn = (words: string) => {
    const [, minutes, seconds] = /stopped at (\d+):(\d\d)/.exec(words) ?? [];
    return Number(minutes) * 60 + Number(seconds);
  };

  test('Play opens VLC, and the bar on every page shows the minute', async () => {
    await openPage('Movies', 'A Thousand Kites 2014');
    await app.press(PLAY);

    const viewer = await vlcWith(at(KITES));
    await app.see(`${BAR}[contains(., "A Thousand Kites") and contains(., "of 1:40")]`);
    await viewer.goTo(40);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(40);
    // It can not be played twice.
    await app.see('//main//button[. = "Playing in VLC" and @aria-disabled = "true"]');
    await app.takePictures('playing-movie-page');
    await app.open('Series');
    const before = await shownSecond();
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThan(before);
    await app.takePictures('playing');

    const { time } = await viewer.status();
    await viewer.close();
    await untilBarIsGone();

    await app.open('Home');
    await app.see(
      '//section[.//h2[. = "Continue watching"]]//a[starts-with(@aria-label, "A Thousand Kites ")]',
    );
    await app.see('//h1[. = "A Thousand Kites"]');
    const stoppedAt = secondIn(await app.words());
    expect(stoppedAt).toBeGreaterThanOrEqual(time - 1);
    expect(stoppedAt).toBeLessThanOrEqual(time + 3);
  });

  test('Continue goes on at that minute, and there is a way to the beginning', async () => {
    await app.open('Home');
    const stoppedAt = secondIn(await app.words());
    await app.press(CONTINUE);

    const viewer = await vlcWith(at(KITES));
    const { time } = await viewer.status();
    expect(time).toBeGreaterThanOrEqual(stoppedAt);
    expect(time).toBeLessThan(stoppedAt + 8);
    await viewer.close();
    await untilBarIsGone();

    await app.press('//main//button[. = "Play from the beginning"]');
    const again = await vlcWith(at(KITES));
    expect((await again.status()).time).toBeLessThan(8);
    await again.goTo(50);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(50);
    await again.close();
    await untilBarIsGone();
  });

  test('at the end of an episode it is watched, and the next one is offered', async () => {
    await openPage('Series', 'Northern Lights 2015');
    await app.press('//button[. = "Play S1 E1"]');
    const viewer = await vlcWith(at(lights(1)));
    await viewer.goTo(15);

    // Nobody closes it. It is over.
    expect(await viewer.untilEnded()).toBe(true);

    await app.see('//dialog[@open][.//h2[. = "Next episode"]]');
    expect(await app.lines('//dialog[@open]')).toEqual([
      'Next episode',
      'Northern Lights',
      'S1 E2, Snow Blind',
      'Play',
      'Close',
    ]);
    // It never starts by itself.
    await wait(2000);
    expect(openIn(disk.path)).toBe(0);
    await app.takePictures('next-episode');

    await app.press('//dialog[@open]//button[. = "Play"]');

    const next = await vlcWith(at(lights(2)));
    await app.see(`${BAR}[contains(., "S1 E2")]`);
    await app.see('//p[contains(., "1 of 14 watched")]');
    await app.see('//button[@aria-label = "The First Watch" and @aria-pressed = "true"]');
    await next.goTo(20);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(20);
    await app.takePictures('playing-series-page');
    await next.close();
    await untilBarIsGone();
    await app.see('//button[. = "Continue S1 E2"]');
    // Its middle was not reached, so there is no next one.
    expect(await app.page.executeScript('return document.querySelector("dialog")')).toBe(
      null,
    );
  });

  test('closing VLC in the last tenth counts as watched too', async () => {
    await openPage('Series', 'Northern Lights 2015');
    await app.press('//button[. = "Continue S1 E2"]');
    const viewer = await vlcWith(at(lights(2)));
    await viewer.goTo(55);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(55);
    await viewer.close();

    await app.see('//dialog[@open]//p[. = "S1 E3, A Lamp in the Window"]');
    await app.press('//dialog[@open]//button[. = "Close"]');
    await app.see('//p[contains(., "2 of 14 watched")]');
    await app.see('//button[. = "Continue S1 E3"]');
  });

  const row = (episode: number) => `//ol/li[${episode}]`;
  /**
   * The rows that have a play button or are lighter, and the one that is next. The next one
   * always has both, and no other row keeps them when the mouse leaves.
   */
  const looks = () => rowsOf(app);

  /** The row of an episode in both sizes of the window, with the mouse on it. */
  const takeRowPictures = async (name: string, episode: number) => {
    await app.pointAt(row(episode));
    await app.takePicture(name);
    await app.resize(SMALLEST);
    await app.pointAt(row(episode));
    await app.takePicture(`${name}-small`);
    await app.resize(NORMAL);
  };

  test('nothing stays on a row that was pressed when the mouse leaves it', async () => {
    await openPage('Series', 'Northern Lights 2015');
    await app.pointAt(row(2), 'press');
    const viewer = await vlcWith(at(lights(2)));
    await app.see(`${row(2)}//p[. = "Playing in VLC"]`);
    // It plays already, so there is nothing to press.
    expect((await looks()).button).toEqual([]);
    await viewer.goTo(20);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(20);
    await takeRowPictures('playing-row', 2);
    await app.pointAt(row(2), 'press');
    await wait(1000);
    expect(openIn(disk.path)).toBe(1);
    await viewer.close();
    await untilBarIsGone();
    await app.pointAt(row(2));
    expect((await looks()).button).toEqual(['2']);
    await takeRowPictures('series-row-started', 2);

    await app.pointAt('//h1');

    expect(await looks()).toEqual({ button: ['2'], lighter: ['2'], next: ['2'] });
    await app.takePicture('series-row-started-rest');
    // A mark is no play, and leaves nothing behind either.
    await app.pointAt(`${row(4)}//button[@aria-pressed]`, 'press');
    await app.pointAt(`${row(4)}//button[@aria-pressed = "true"]`, 'press');
    await app.pointAt('//h1');
    expect(await looks()).toEqual({ button: ['2'], lighter: ['2'], next: ['2'] });
    expect(openIn(disk.path)).toBe(0);
  });

  test('nothing stays on a row after the question which copy to play', async () => {
    await openPage('Series', 'The Clockmakers 2018');
    await app.pointAt(row(1), 'press');
    await app.see('//dialog[@open][.//h2[. = "Which copy do you want to play?"]]');
    await app.pointAt('//dialog[@open]//li//button[contains(., "480p")]', 'press');

    const viewer = await vlcWith(at(TICK_SMALL));
    await app.pointAt('//h1');
    expect((await looks()).button).toEqual([]);
    await viewer.close();
    await untilBarIsGone();
    expect(await looks()).toEqual({ button: ['1'], lighter: ['1'], next: ['1'] });
    await app.takePicture('series-row-after-question');
  });

  test('the row of a started episode goes on, and has a way to the beginning', async () => {
    await openPage('Series', 'Northern Lights 2015');
    await app.pointAt(row(2), 'press');
    const viewer = await vlcWith(at(lights(2)));
    await goesOnAt(viewer, 20);
    await viewer.close();
    await untilBarIsGone();

    await app.pointAt(row(2));
    await app.pointAt(`${row(2)}//button[. = "Play from the beginning"]`, 'press');

    const again = await vlcWith(at(lights(2)));
    expect((await again.status()).time).toBeLessThan(8);
    await again.close();
    await untilBarIsGone();
    await app.pointAt('//h1');
    expect(await looks()).toEqual({ button: ['3'], lighter: ['3'], next: ['3'] });
  });

  test('of two copies the viewer picks one, and Continue opens it again', async () => {
    await openPage('Movies', 'Foggy Harbor 2008');
    await app.press(PLAY);
    await app.see('//dialog[@open][.//h2[. = "Which copy do you want to play?"]]');
    expect(openIn(disk.path)).toBe(0);
    await app.takePictures('copies');
    await app.press('//dialog[@open]//button[. = "Cancel"]');
    await app.press(PLAY);

    await app.press('//dialog[@open]//li//button[contains(., "720p")]');

    const viewer = await vlcWith(at(HARBOR_SMALL));
    await viewer.goTo(60);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(60);
    await viewer.close();
    await untilBarIsGone();
    await app.press(CONTINUE);
    const again = await vlcWith(at(HARBOR_SMALL));
    await goesOnAt(again, 60);
    await again.close();
    await untilBarIsGone();
  });

  test('VLC stays closed when the viewer closes it as soon as it opens', async () => {
    await openPage('Movies', 'Foggy Harbor 2008');
    await app.press(CONTINUE);
    await expect.poll(() => openIn(disk.path), { interval: 20, timeout: 9000 }).toBe(1);
    const [program] = playing(disk.path);
    while (program && !hasWindow(program)) {
      await wait(20);
    }
    pressClose(program as Program);

    await untilBarIsGone();
    await wait(3000);
    expect(openIn(disk.path)).toBe(0);
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(HARBOR_SMALL));
    await goesOnAt(viewer, 60);
    await viewer.close();
    await untilBarIsGone();
  });

  test('Play while VLC is open saves that minute and takes its place', async () => {
    await openPage('Movies', 'Foggy Harbor 2008');
    await app.press(CONTINUE);
    const before = await vlcWith(at(HARBOR_SMALL));
    await before.goTo(80);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(80);
    await openPage('Movies', 'Glass Orchard 2021');
    await app.press(PLAY);

    const viewer = await vlcWith(at(ORCHARD));
    expect(isRunning(before.program)).toBe(false);
    expect(openIn(disk.path)).toBe(1);
    await app.see(`${BAR}[contains(., "Glass Orchard")]`);

    // Its subtitles are in a folder beside it.
    await expect
      .poll(async () => {
        const { information } = await viewer.status();
        return Object.values(information.category).map((track) => track.Type);
      })
      .toContain('Subtitle');
    await viewer.goTo(30);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(30);
    await viewer.close();
    await untilBarIsGone();

    await app.open('Home');
    await app.see('//h1[. = "Glass Orchard"]');
    await app.takePictures('home-started');
    await app.press('//main//a[starts-with(@aria-label, "Foggy Harbor ")]');
    await app.press(CONTINUE);
    const again = await vlcWith(at(HARBOR_SMALL));
    await goesOnAt(again, 80);
    await again.close();
    await untilBarIsGone();
  });

  test('pressing Play many times at once opens one VLC', async () => {
    await openPage('Movies', 'The Night Bakery 2023');
    const play = await app.see(PLAY);
    await app.page.executeScript(
      'for (let i = 0; i < 5; i += 1) { arguments[0].click(); }',
      play,
    );
    const viewer = await vlcWith(at(BAKERY));
    await wait(1500);
    expect(openIn(disk.path)).toBe(1);
    expect(isRunning(viewer.program)).toBe(true);
    await viewer.close();
    await untilBarIsGone();
  });

  test('many videos one after the other leave only the last one open', async () => {
    await openPage('Series', 'Northern Lights 2015');
    await app.page.executeScript(`
      for (const row of [...document.querySelectorAll('ol li')].slice(0, 3)) {
        row.querySelector('button[aria-label^="Play"], button[aria-label^="Continue"]').click();
      }
    `);
    const viewer = await vlcWith(at(lights(3)));
    await wait(1500);
    expect(openIn(disk.path)).toBe(1);
    await app.see(`${BAR}[contains(., "S1 E3")]`);
    await viewer.close();
    await untilBarIsGone();
    expect(await app.words()).not.toContain('could not');
  });

  test('a damaged video plays, and the bar says that no minute is saved', async () => {
    await openPage('Movies', 'Twelve Violins 1995');
    await app.press(PLAY);

    const viewer = await vlcWith(at(DAMAGED));
    await app.see(
      `${BAR}//p[. = "This file does not say how long it is, so its minutes can not be saved. It may be damaged."]`,
    );
    await app.takePictures('playing-damaged');
    await viewer.close();
    await untilBarIsGone();
    await app.see(PLAY);
  });

  test('a video that is gone from the disk is not played, and the app says so', async () => {
    rmSync(at(REMOVED));
    await openPage('Movies', 'Under the Marble Bridge 2012');
    await app.press(PLAY);

    expect(await app.text('//*[@role = "alert"]')).toBe(
      `${at(REMOVED)} is not there. If it is on another drive, connect it and try again.`,
    );
    expect(openIn(disk.path)).toBe(0);
    await app.takePictures('playing-gone');
    await app.press('//button[. = "Close"]');
    await app.see(PLAY);
  });

  test('a video that stands still for more than a minute still shows as open', async () => {
    await openPage('Movies', 'The Night Bakery 2023');
    await app.press('//main//button[. = "Play" or . = "Continue"]');
    const viewer = await vlcWith(at(BAKERY));
    await viewer.goTo(35);
    await viewer.pause();
    const { time } = await viewer.status();

    await wait(70_000);

    expect(Math.abs((await shownSecond()) - time)).toBeLessThanOrEqual(1);
    await viewer.pause();
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThan(time + 1);
    await viewer.close();
    await untilBarIsGone();
  }, 120_000);

  test('a scan does not disturb the video that plays', async () => {
    await openPage('Movies', 'A Thousand Kites 2014');
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(KITES));
    await app.see(`${BAR}[contains(., "of 1:40")]`);
    await app.open('Settings');
    writeFileSync(at('Films/Winter Compass (2024).mkv'), '');
    await app.press('//button[. = "Scan again"]');
    await app.see('//p[starts-with(., "1 file added")]');

    const before = await shownSecond();
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThan(before);
    await viewer.goTo(55);
    // Forgaya looks twice a second, so it needs a moment to see that.
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(55);
    await viewer.close();
    await untilBarIsGone();
    await app.open('Home');
    await expect.poll(async () => secondIn(await app.words())).toBeGreaterThanOrEqual(55);
  });

  test('closing Forgaya leaves the video open, and its minutes are still saved', async () => {
    await openPage('Movies', 'A Thousand Kites 2014');
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(KITES));
    await viewer.goTo(60);
    await app.see(BAR);

    pressClose(app.program);
    await expect.poll(isShown, { timeout: 5000 }).toBe(false);
    await wait(3000);
    expect((await viewer.status()).state).toBe('playing');
    await viewer.goTo(75);
    await wait(2000);
    await viewer.close();
    // Nothing is left to save, so the hidden app ends too.
    expect(await untilEnded(app.program)).toBe(true);
    await app.close();

    app = await open();
    await app.see('//h1[. = "A Thousand Kites"]');
    const stoppedAt = secondIn(await app.words());
    expect(stoppedAt).toBeGreaterThanOrEqual(75);
    expect(stoppedAt).toBeLessThan(85);
  }, 60_000);

  test('an episode that ends while Forgaya is closed is watched', async () => {
    await openPage('Series', 'Northern Lights 2015');
    await app.press('//button[. = "Continue S1 E3"]');
    const viewer = await vlcWith(at(lights(3)));
    await viewer.goTo(52);
    pressClose(app.program);
    expect(await viewer.untilEnded()).toBe(true);
    expect(await untilEnded(app.program)).toBe(true);
    await app.close();

    app = await open();
    await openPage('Series', 'Northern Lights 2015');
    await app.see('//p[contains(., "3 of 14 watched")]');
    await app.see('//button[. = "Continue S1 E4"]');
  }, 60_000);

  test('opening Forgaya again while the video plays brings the first window back', async () => {
    await openPage('Movies', 'A Thousand Kites 2014');
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(KITES));
    await viewer.goTo(20);
    await app.see(BAR);
    pressClose(app.program);
    await expect.poll(isShown, { timeout: 5000 }).toBe(false);

    const second = spawn(PROGRAM, [], { env: environment(data, { vlc }) });
    const ended = new Promise((done) => second.on('exit', done));
    expect(await Promise.race([ended, wait(10_000, 'still open')])).toBe(0);

    await expect.poll(isShown, { timeout: 5000 }).toBe(true);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(20);
    await viewer.close();
    await untilBarIsGone();
    // The viewer came back, so now it stays.
    await wait(1000);
    expect(isRunning(app.program)).toBe(true);
  }, 60_000);

  test('a crash of Forgaya loses a few seconds and not the minute', async () => {
    await openPage('Movies', 'The Night Bakery 2023');
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(BAKERY));
    await viewer.goTo(55);
    await wait(8000);
    const { time } = await viewer.status();
    process.kill(app.program.pid, 'SIGKILL');
    await untilEnded(app.program);
    await app.close();
    expect(isRunning(viewer.program)).toBe(true);

    app = await open();
    await app.see('//h1[. = "The Night Bakery"]');
    const stoppedAt = secondIn(await app.words());
    expect(stoppedAt).toBeGreaterThanOrEqual(time - 7);
    expect(stoppedAt).toBeLessThanOrEqual(time);
    await viewer.close();
  }, 60_000);

  test('a movie that is marked while it plays stays watched', async () => {
    await openPage('Movies', 'Glass Orchard 2021');
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(ORCHARD));
    await viewer.goTo(40);
    await expect.poll(shownSecond, { timeout: 5000 }).toBeGreaterThanOrEqual(40);

    await app.press('//main//button[. = "Mark as watched"]');
    // Longer than the time between two saved minutes.
    await wait(7000);
    await app.see('//main//button[. = "Mark as not watched"]');
    expect(await shownSecond()).toBeGreaterThanOrEqual(45);
    await viewer.close();
    await untilBarIsGone();

    await app.see(PLAY);
    await app.open('Home');
    await app.see('//h2[. = "Continue watching"]');
    expect(await app.words()).not.toMatch(/Glass Orchard\n.* left/);
  }, 60_000);

  test('a title goes out of Continue watching, and comes back when it plays', async () => {
    const card =
      '//a[starts-with(@aria-label, "The Night Bakery ") and contains(., " left")]';
    const button =
      '//button[@aria-label = "Remove The Night Bakery from Continue watching"]';
    await app.open('Home');
    await app.pointAt(card);
    await app.see(button);
    await app.takePicture('continue-remove');

    await app.pointAt(button, 'press');

    const cards = () => app.page.findElements(By.xpath(card));
    await expect.poll(async () => (await cards()).length).toBe(0);
    await app.takePicture('continue-removed');
    // Its minute is still there, also after a restart.
    await app.close();
    app = await open();
    await app.see('//h2[. = "Continue watching"]');
    expect(await cards()).toHaveLength(0);
    await openPage('Movies', 'The Night Bakery 2023');
    await app.press(CONTINUE);
    const viewer = await vlcWith(at(BAKERY));
    await goesOnAt(viewer, 45);
    await wait(2000);
    await viewer.close();
    await untilBarIsGone();
    await app.open('Home');
    await app.see(card);
  }, 60_000);

  test('without VLC the app says where to get it', async () => {
    await app.close();
    app = await openAppWindow(data, { tmdb: tmdb.address });
    await openPage('Movies', 'Glass Orchard 2021');
    await app.press(PLAY);

    await app.see(
      '//*[@role = "alert" and starts-with(., "VLC is not on this computer.")]',
    );
    await app.takePictures('vlc-missing');
  });
});
