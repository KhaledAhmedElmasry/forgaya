import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, openAppWindow } from './appWindow';

let app: AppWindow;

beforeAll(async () => {
  app = await openAppWindow();
});

afterAll(async () => {
  await app?.close();
});

const title = () => app.page.$('h1').getText();

test('the window opens on Home', async () => {
  await app.page.$('h1').waitForDisplayed();

  expect(await title()).toBe('Your library is empty');
  await app.takePicture('home');
});

test.each([
  ['Movies', 'No movies yet'],
  ['Series', 'No series yet'],
  ['Search', 'Nothing to search yet'],
  ['Settings', 'Nothing to set up yet'],
])('pressing %s in the sidebar opens its page', async (link, says) => {
  await app.page.$('nav').$(`a*=${link}`).click();

  expect(await title()).toBe(link);
  expect(await app.page.$(`h2=${says}`).isDisplayed()).toBe(true);
  await app.takePicture(link.toLowerCase());
});

test('Settings shows the version of the built app', async () => {
  await app.page.$('nav').$('a*=Settings').click();

  await expect
    .poll(() => app.page.$('section[aria-labelledby="about"]').getText())
    .toContain('Version 0.1.0');
});

test('the words are drawn in Inter, which comes with the app', async () => {
  const loaded = await app.page.execute(() =>
    [...document.fonts]
      .filter((font) => font.status === 'loaded')
      .map((font) => font.family.replaceAll('"', '')),
  );

  expect(loaded).toContain('Inter Variable');
});
