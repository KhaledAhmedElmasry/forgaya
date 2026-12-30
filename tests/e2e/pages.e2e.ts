import { By, until } from 'selenium-webdriver';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { version } from '../../package.json';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';

const data = makeTestFolder();
let app: AppWindow;

beforeAll(async () => {
  app = await openAppWindow(data.path);
  await app.page.wait(until.elementLocated(By.css('h1')), 10_000);
});

afterAll(async () => {
  await app?.close();
  data.remove();
});

test('the window opens on Home', async () => {
  await app.see('//h1[. = "Your library is empty"]');
  await app.takePicture('empty-home');
});

test.each([
  ['Movies', 'No movies yet'],
  ['Series', 'No series yet'],
  ['Settings', 'Your folders'],
])('pressing %s in the sidebar opens its page', async (link, says) => {
  await app.open(link);

  // The old page may still be leaving, so look until the new one is there.
  await app.see(`//h1[. = "${link}"]`);
  const message = app.page.findElement(By.xpath(`//h2[. = "${says}"]`));
  expect(await message.isDisplayed()).toBe(true);
  await app.takePicture(`empty-${link.toLowerCase()}`);
});

test('Settings shows the version of the built app', async () => {
  await app.open('Settings');

  const about = app.page.findElement(By.xpath('//section[h2[. = "About"]]'));
  await expect.poll(() => about.getText()).toContain(`Version ${version}`);
});

test('the words are drawn in Inter, which comes with the app', async () => {
  const loaded = await app.page.executeScript<string[]>(`
    return [...document.fonts]
      .filter((font) => font.status === 'loaded')
      .map((font) => font.family.replaceAll('"', ''));
  `);

  expect(loaded).toContain('Inter Variable');
});

test('code and styles slipped into a page are not run', async () => {
  const [ranCode, color] = await app.page.executeScript<[boolean, string]>(`
    const code = document.createElement('script');
    code.textContent = 'window.slippedIn = true';
    const style = document.createElement('style');
    style.textContent = 'h1 { color: rgb(1, 2, 3) }';
    document.body.append(code, style);
    const color = getComputedStyle(document.querySelector('h1')).color;
    code.remove();
    style.remove();
    return [window.slippedIn === true, color];
  `);

  expect(ranCode).toBe(false);
  expect(color).not.toBe('rgb(1, 2, 3)');
});

// A box to tick, a scrollbar or a list that the system draws would be white otherwise.
test('what the system draws is dark too', async () => {
  const scheme = await app.page.executeScript(
    'return getComputedStyle(document.documentElement).colorScheme',
  );
  expect(scheme).toBe('dark');
});
