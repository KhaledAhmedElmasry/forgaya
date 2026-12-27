import { type ChildProcess, spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { Builder, Capabilities, type WebDriver } from 'selenium-webdriver';

const DRIVER_PORT = 4444;
const PICTURES = resolve('tests/e2e/pictures');
const PROGRAM = resolve(
  'target/debug',
  process.platform === 'win32' ? 'forgaya.exe' : 'forgaya',
);

export type AppWindow = {
  page: WebDriver;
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
 * saves goes into `data`, so it starts new when that folder is empty.
 */
export async function openAppWindow(data: string): Promise<AppWindow> {
  if (!existsSync(PROGRAM)) {
    throw new Error(`Build the app first: pnpm tauri build --debug --no-bundle`);
  }

  const driver = spawn('tauri-driver', [], {
    stdio: 'ignore',
    env: { ...process.env, FORGAYA_TEST_DATA: data },
  });
  await untilReady(driver);

  const capabilities = new Capabilities();
  capabilities.set('tauri:options', { application: PROGRAM });
  capabilities.setBrowserName('wry');

  const page = await new Builder()
    .withCapabilities(capabilities)
    .usingServer(`http://127.0.0.1:${DRIVER_PORT}/`)
    .build();

  return {
    page,
    takePicture: async (name) => {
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
