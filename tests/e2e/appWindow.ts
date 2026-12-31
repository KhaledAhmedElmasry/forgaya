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
import { isRunning, type Program, programs, untilEnded } from './processes';

const DRIVER_PORT = 4444;
/** How long something may take to show, in milliseconds. */
const WAIT = 10_000;
/** How long the app may take to open. Without an end, nobody would learn that it did not. */
const OPENS_WITHIN = 20_000;
const PICTURES = resolve('tests/e2e/pictures');
export const PROGRAM = resolve(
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

/** The links move when the search comes or goes, and a press would miss one that moves. */
const UNTIL_MENU_IS_STILL = `
  const done = arguments[0];
  const moves = document.querySelector('nav').parentElement.getAnimations({ subtree: true });
  Promise.allSettled(moves.map((move) => move.finished)).then(done);
`;

/** The size of the page in the window, as in `src-tauri/tauri.conf.json`. */
export const NORMAL = { width: 1280, height: 760 };
export const SMALLEST = { width: 960, height: 600 };
type Size = typeof NORMAL;

export type AppWindow = {
  page: WebDriver;
  /** Waits until something shows, and gives it. */
  see: (path: string) => Promise<WebElement>;
  text: (path: string) => Promise<string>;
  /** The words of something that shows, line by line. */
  lines: (path: string) => Promise<string[]>;
  press: (path: string) => Promise<void>;
  /** Moves the mouse over something, and with `press` it is pressed there too. */
  pointAt: (path: string, how?: 'press') => Promise<void>;
  /** Replaces the words in a box. */
  type: (path: string, words: string) => Promise<void>;
  /** Opens a page from the sidebar. */
  open: (page: string) => Promise<void>;
  /** All the words beside the sidebar. */
  words: () => Promise<string>;
  /** Saves how the window looks, once its posters are drawn. */
  takePicture: (name: string) => Promise<void>;
  /** The same, and once more in the smallest window that the app allows. */
  takePictures: (name: string) => Promise<void>;
  resize: (size: Size) => Promise<void>;
  /** The running app itself. */
  program: Program;
  close: () => Promise<void>;
};

/** A folder for one test file, which is removed when it ends. */
export function makeTestFolder() {
  const path = mkdtempSync(join(tmpdir(), 'forgaya-'));
  return { path, remove: () => rmSync(path, { recursive: true, force: true }) };
}

type StandIns = {
  /** The address of the server that stands in for TMDB. */
  tmdb?: string;
  /** The address of the server that stands in for TrackIt. */
  trackit?: string;
  /** The file that gets the address of a page, in place of the browser. */
  browser?: string;
  /** The file that gets what would show as notifications of Windows. */
  desktop?: string;
  /** Acts as if there was an icon near the clock, so the app stays when its window closes. */
  hasTray?: boolean;
  /** The program to open as VLC. Without it, the app finds no VLC. */
  vlc?: string;
  /** The story worlds that the app knows, as in `universes.txt`. */
  universes?: string;
  /** Where newer versions are, and the file that stands in for the installed program. */
  updates?: { address: string; key: string; program: string };
};

/** What the app is started with in a test. A second start needs the same. */
export const environment = (
  data: string,
  { tmdb, trackit, browser, desktop, hasTray, vlc, universes, updates }: StandIns = {},
) => ({
  ...process.env,
  FORGAYA_TEST_DATA: data,
  ...(tmdb === undefined ? {} : { FORGAYA_TEST_TMDB: tmdb }),
  ...(trackit === undefined ? {} : { FORGAYA_TEST_TRACKIT: trackit }),
  ...(browser === undefined ? {} : { FORGAYA_TEST_BROWSER: browser }),
  ...(desktop === undefined ? {} : { FORGAYA_TEST_DESKTOP: desktop }),
  ...(hasTray ? { FORGAYA_TEST_TRAY: '1' } : {}),
  ...(vlc === undefined ? {} : { FORGAYA_TEST_VLC: vlc }),
  ...(universes === undefined ? {} : { FORGAYA_TEST_UNIVERSES: universes }),
  ...(updates === undefined
    ? {}
    : {
        FORGAYA_TEST_UPDATES: updates.address,
        FORGAYA_TEST_UPDATE_KEY: updates.key,
        FORGAYA_TEST_PROGRAM: updates.program,
      }),
});

/**
 * Opens the built app through tauri-driver, the way a person would see it. What it
 * saves goes into `data`, so it starts new when that folder is empty.
 */
export async function openAppWindow(
  data: string,
  standIns: StandIns = {},
): Promise<AppWindow> {
  if (!existsSync(PROGRAM)) {
    throw new Error(`Build the app first: pnpm tauri build --debug --no-bundle`);
  }
  // It would open the app with the folders of another test.
  if (await answers()) {
    throw new Error(`Something else already listens on port ${DRIVER_PORT}`);
  }

  const before = openApps();
  const driver = spawn('tauri-driver', [], {
    stdio: 'ignore',
    env: environment(data, standIns),
  });
  await untilReady(driver);

  const capabilities = new Capabilities();
  capabilities.set('tauri:options', { application: PROGRAM });
  capabilities.setBrowserName('wry');

  const opening = new Builder()
    .withCapabilities(capabilities)
    .usingServer(`http://127.0.0.1:${DRIVER_PORT}/`)
    .build();
  const page = await Promise.race([opening, wait(OPENS_WITHIN, null, { ref: false })]);
  const program = openApps().find(({ pid }) => !before.some((app) => app.pid === pid));
  if (page === null || program === undefined) {
    driver.kill();
    throw new Error('the app did not open');
  }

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
          // While a page slides in, something else can be at the place that is pressed.
          if (
            problem instanceof error.StaleElementReferenceError ||
            problem instanceof error.ElementClickInterceptedError
          ) {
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

  const resize = async (size: Size) => {
    await page.manage().window().setRect(size);
    await page.wait(
      () => page.executeScript('return window.innerWidth === arguments[0]', size.width),
      WAIT,
      `the window did not get ${size.width} wide`,
    );
  };

  const takePicture = async (name: string) => {
    await page.executeAsyncScript(UNTIL_DRAWN);
    mkdirSync(PICTURES, { recursive: true });
    writeFileSync(
      resolve(PICTURES, `${name}.png`),
      await page.takeScreenshot(),
      'base64',
    );
  };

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
    pointAt: (path, how) =>
      use(path, async (origin) => {
        await page.executeScript(
          'arguments[0].scrollIntoView({ block: "nearest" })',
          origin,
        );
        const mouse = page.actions().move({ origin });
        await (how === 'press' ? mouse.click() : mouse).perform();
      }),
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
      await page.executeAsyncScript(UNTIL_MENU_IS_STILL);
    },
    words: () => page.findElement(By.css('main')).getText(),
    takePicture,
    takePictures: async (name) => {
      await takePicture(name);
      await resize(SMALLEST);
      await takePicture(`${name}-small`);
      await resize(NORMAL);
    },
    resize,
    program,
    close: async () => {
      if (isRunning(program)) {
        await page.quit();
        // The driver ends the app, so it has to stay until that is done.
        if (!(await untilEnded(program))) {
          process.kill(program.pid, 'SIGKILL');
        }
      }
      driver.kill();
    },
  };
}

const openApps = () => programs().filter(({ words }) => words.startsWith(PROGRAM));

const answers = async () => {
  const answer = await fetch(`http://127.0.0.1:${DRIVER_PORT}/status`).catch(() => null);
  return answer?.ok === true;
};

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
    if (await answers()) {
      return;
    }
  }
  throw new Error('tauri-driver did not get ready');
}
