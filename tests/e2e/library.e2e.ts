import { renameSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { By, until } from 'selenium-webdriver';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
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

const see = async (path: string) => {
  const element = await app.page.wait(until.elementLocated(By.xpath(path)), 10_000);
  await app.page.wait(until.elementIsVisible(element), 10_000);
  return element;
};
const press = async (path: string) => (await see(path)).click();
const open = (page: string) => press(`//nav//a[contains(., "${page}")]`);
const words = async () => app.page.findElement(By.css('main')).getText();

test('choosing the folders in the window finds the library on the disk', async () => {
  await press('//main//a[. = "Choose folders"]');
  // The folder window belongs to the system, and this test can not press its
  // buttons. So only its answer is given here, and everything else is real.
  await app.page.executeScript(
    `const ask = window.fetch;
     const headers = { 'Content-Type': 'application/json', 'Tauri-Response': 'ok' };
     const answer = JSON.stringify(arguments[0]);
     window.fetch = (address, ...rest) =>
       String(address).endsWith('/pick_main_folder')
         ? Promise.resolve(new Response(answer, { headers }))
         : ask(address, ...rest);`,
    { path: media, subfolders: ['Films', 'Other', 'Shows'] },
  );

  await press('//button[. = "Choose the main folder"]');
  await press('//fieldset[contains(., "movies")]//label[. = "Films"]');
  await press('//fieldset[contains(., "series")]//label[. = "Shows"]');
  await see('//button[. = "Scan my folders" and not(@disabled)]');
  await app.takePicture('folders');
  await press('//button[. = "Scan my folders"]');

  await see('//h1[. = "Your library is ready"]');
  expect(await words()).toContain('13 movies and 4 series');
  await app.takePicture('home-ready');
});

test('a set is one card that opens to show its movies', async () => {
  await open('Movies');
  await see('//li[contains(., "Copper Tide") and contains(., "1999")]');
  expect(await words()).not.toContain('Paper Lantern Returns');
  await app.takePicture('movies-found');

  await press('//a[contains(., "Paper Lantern")]');

  await see('//li[contains(., "Paper Lantern Returns") and contains(., "2009")]');
  await app.takePicture('movie-set');
});

test('a series opens to show its episodes, and zipped seasons say so', async () => {
  await open('Series');

  await press('//button[contains(., "Northern Lights")]');
  await press('//button[contains(., "Old Riders")]');

  const season = await see('//section[h2[. = "Season 2"]][ol]');
  expect(await season.getText()).toBe('Season 2123456');
  expect(await words()).toContain('Unzip it to watch it here.');
  await app.takePicture('series-found');
});

test('Settings finds what changed on the disk, and names the file it could not place', async () => {
  await open('Settings');
  await see('//section[h2[. = "1 file needs your help"]]//li[contains(., "no number")]');
  writeFileSync(join(media, 'Films/Winter Compass (2024).mkv'), '');
  rmSync(join(media, 'Films/Quiet Engines (1987).avi'));

  await press('//button[. = "Scan again"]');

  await see('//p[starts-with(., "1 file added, 0 changed, 1 removed.")]');
  await app.takePicture('settings-found');
  await open('Movies');
  await see('//li[contains(., "Winter Compass")]');
  expect(await words()).not.toContain('Quiet Engines');
});

test('after a restart without the drive, the library is still there', async () => {
  await app.close();
  renameSync(media, `${media} unplugged`);

  app = await openAppWindow(data);

  await see('//h1[. = "Your library is ready"]');
  const notice = await see('//p[@role = "alert"]');
  expect(await notice.getText()).toContain(`${join(media, 'Films')} is not there.`);
  await open('Movies');
  await see('//li[contains(., "Winter Compass")]');
  await app.takePicture('drive-missing');
});
