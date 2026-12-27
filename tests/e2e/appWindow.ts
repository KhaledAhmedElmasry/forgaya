import { type ChildProcess, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import {
  Builder,
  By,
  Capabilities,
  error,
  type WebDriver,
  type WebElement,
} from 'selenium-webdriver';

const DRIVER_PORT = 4444;
/** How long something may take to show, in milliseconds. */
const WAIT = 10_000;
const PICTURES = resolve('tests/e2e/pictures');
const PROGRAM = resolve(
  'target/debug',
  process.platform === 'win32' ? 'forgaya.exe' : 'forgaya',
);

/**
 * A poster that is loaded can still take a moment to show, and no event tells
 * when. So this gives the window a little time after the last one in view.
 */
const UNTIL_DRAWN = `
  const done = arguments[0];
  const inView = [...document.images].filter((image) => {
    const { top, bottom } = image.getBoundingClientRect();
    return bottom > 0 && top < window.innerHeight;
  });
  Promise.allSettled(inView.map((image) => image.decode()))
    .then(() => setTimeout(done, 300));
`;

export type AppWindow = {
  page: WebDriver;
  /** Waits until something shows, and gives it. */
  see: (path: string) => Promise<WebElement>;
  text: (path: string) => Promise<string>;
  /** The words of something that shows, line by line. */
  lines: (path: string) => Promise<string[]>;
  press: (path: string) => Promise<void>;
  /** Replaces the words in a box. */
  type: (path: string, words: string) => Promise<void>;
  /** Opens a page from the sidebar. */
  open: (page: string) => Promise<void>;
  /** All the words beside the sidebar. */
  words: () => Promise<string>;
  /** Saves how the window looks, once its posters are drawn. */
  takePicture: (name: string) => Promise<void>;
  close: () => Promise<void>;
};

/** A folder for one test file, which is removed when it ends. */
export function makeTestFolder() {
  const path = mkdtempSync(join(tmpdir(), 'forgaya-'));
  return { path, remove: () => rmSync(path, { recursive: true, force: true }) };
}

/**
 * Opens the built app through tauri-driver, the way a person would see it. What it
 * saves goes into `data`, so it starts new when that folder is empty. `tmdb` is the
 * address of the server that stands in for TMDB.
 */
export async function openAppWindow(data: string, tmdb?: string): Promise<AppWindow> {
  if (!existsSync(PROGRAM)) {
    throw new Error(`Build the app first: pnpm tauri build --debug --no-bundle`);
  }

  const driver = spawn('tauri-driver', [], {
    stdio: 'ignore',
    env: {
      ...process.env,
      FORGAYA_TEST_DATA: data,
      ...(tmdb === undefined ? {} : { FORGAYA_TEST_TMDB: tmdb }),
    },
  });
  await untilReady(driver);

  const capabilities = new Capabilities();
  capabilities.set('tauri:options', { application: PROGRAM });
  capabilities.setBrowserName('wry');

  const page = await new Builder()
    .withCapabilities(capabilities)
    .usingServer(`http://127.0.0.1:${DRIVER_PORT}/`)
    .build();

  /**
   * Waits until something shows, and uses it. A page can draw it anew in between,
   * and then this looks again.
   */
  const use = async <T>(path: string, act: (element: WebElement) => Promise<T>) => {
    const used = await page.wait(
      async () => {
        try {
          const [element] = await page.findElements(By.xpath(path));
          return element && (await element.isDisplayed())
            ? { answer: await act(element) }
            : null;
        } catch (problem) {
          if (problem instanceof error.StaleElementReferenceError) {
            return null;
          }
          throw problem;
        }
      },
      WAIT,
      path,
    );
    if (used === null) {
      throw new Error(`${path} does not show`);
    }
    return used.answer;
  };
  const press = (path: string) => use(path, (element) => element.click());

  return {
    page,
    see: (path) => use(path, async (element) => element),
    text: (path) => use(path, (element) => element.getText()),
    // Not every driver keeps the lines apart, so the page itself is asked.
    lines: async (path) => {
      const text = await use(path, (element) =>
        page.executeScript<string>('return arguments[0].innerText', element),
      );
      return text.split('\n').filter((line) => line.trim() !== '');
    },
    press,
    type: (path, words) =>
      use(path, async (box) => {
        await box.clear();
        await box.sendKeys(words);
      }),
    open: async (name) => {
      const link = `//nav//a[contains(., "${name}")]`;
      await press(link);
      // The old page may still be leaving, so wait until the new one is there.
      await use(`${link}[@aria-current = "page"]`, async () => {});
    },
    words: () => page.findElement(By.css('main')).getText(),
    takePicture: async (name) => {
      await page.executeAsyncScript(UNTIL_DRAWN);
      mkdirSync(PICTURES, { recursive: true });
      writeFileSync(
        resolve(PICTURES, `${name}.png`),
        await page.takeScreenshot(),
        'base64',
      );
    },
    close: async () => {
      await page.quit();
      driver.kill();
    },
  };
}

async function untilReady(driver: ChildProcess) {
  let failure: Error | undefined;
  driver.on('error', (error) => {
    failure = error;
  });

  for (let tries = 0; tries < 50; tries += 1) {
    await wait(200);
    if (failure !== undefined) {
      throw new Error('tauri-driver could not start', { cause: failure });
    }
    const answer = await fetch(`http://127.0.0.1:${DRIVER_PORT}/status`).catch(
      () => null,
    );
    if (answer?.ok) {
      return;
    }
  }
  throw new Error('tauri-driver did not get ready');
}
