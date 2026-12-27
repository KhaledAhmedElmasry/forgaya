import { type ChildProcess, spawn } from 'node:child_process';
import { existsSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { type Browser, remote } from 'webdriverio';

const DRIVER_PORT = 4444;
const PICTURES = resolve('tests/e2e/pictures');
const PROGRAM = resolve(
  'target/debug',
  process.platform === 'win32' ? 'forgaya.exe' : 'forgaya',
);

export type AppWindow = {
  page: Browser;
  takePicture: (name: string) => Promise<void>;
  close: () => Promise<void>;
};

/** Opens the built app through tauri-driver, the way a person would see it. */
export async function openAppWindow(): Promise<AppWindow> {
  if (!existsSync(PROGRAM)) {
    throw new Error(`Build the app first: pnpm tauri build --debug --no-bundle`);
  }

  const driver = spawn('tauri-driver', [], { stdio: 'ignore' });
  await untilReady(driver);

  const page = await remote({
    hostname: '127.0.0.1',
    port: DRIVER_PORT,
    logLevel: 'error',
    capabilities: { 'tauri:options': { application: PROGRAM } } as object,
  });

  return {
    page,
    takePicture: async (name) => {
      mkdirSync(PICTURES, { recursive: true });
      await page.saveScreenshot(resolve(PICTURES, `${name}.png`));
    },
    close: async () => {
      await page.deleteSession();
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
