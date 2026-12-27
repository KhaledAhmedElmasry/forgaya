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

const title = () => app.page.findElement(By.css('h1')).getText();

const press = async (link: string) => {
  await app.page.findElement(By.xpath(`//nav//a[contains(., "${link}")]`)).click();
};

test('the window opens on Home', async () => {
  expect(await title()).toBe('Your library is empty');
  await app.takePicture('home');
});

test.each([
  ['Movies', 'No movies yet'],
  ['Series', 'No series yet'],
  ['Search', 'Nothing to search yet'],
  ['Settings', 'Your folders'],
])('pressing %s in the sidebar opens its page', async (link, says) => {
  await press(link);

  // The old page may still be leaving, so look until the new one is there.
  await expect.poll(title).toBe(link);
  const message = app.page.findElement(By.xpath(`//h2[. = "${says}"]`));
  expect(await message.isDisplayed()).toBe(true);
  await app.takePicture(link.toLowerCase());
});

test('Settings shows the version of the built app', async () => {
  await press('Settings');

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
