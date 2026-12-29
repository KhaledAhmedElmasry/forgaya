import { readFileSync, writeFileSync } from 'node:fs';
import { createServer, type Server, type ServerResponse } from 'node:http';
import type { AddressInfo } from 'node:net';
import { join } from 'node:path';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { type AppWindow, makeTestFolder, openAppWindow } from './appWindow';
import { isRunning, untilEnded } from './processes';

const file = (name: string) => readFileSync(`tests/setup/update/${name}`);
const installer = file('installer');

const disk = makeTestFolder();
/** Stands in for the installed program. The running one is never touched. */
const program = join(disk.path, 'forgaya');
let server: Server;
let app: AppWindow;
/** Sends the rest of the download. */
let finish: (response: ServerResponse) => void = (response) =>
  response.end(installer.subarray(50));

beforeAll(async () => {
  writeFileSync(program, 'the old version', { mode: 0o755 });
  server = createServer((request, response) => {
    const address = `http://${request.headers.host}`;
    if (request.url === '/installer') {
      response.writeHead(200, { 'content-length': installer.length });
      response.write(installer.subarray(0, 50));
      finish(response);
      return;
    }
    const signature = file('signature').toString();
    const platform = { signature, url: `${address}/installer` };
    response.end(
      JSON.stringify({
        version: '99.0.0',
        platforms: { 'linux-x86_64': platform, 'windows-x86_64': platform },
      }),
    );
  });
  await new Promise<void>((ready) => server.listen(0, '127.0.0.1', ready));
  const { port } = server.address() as AddressInfo;
  app = await openAppWindow(join(disk.path, 'data'), {
    updates: {
      address: `http://127.0.0.1:${port}/latest.json`,
      key: file('public-key').toString(),
      program,
    },
  });
});

afterAll(async () => {
  await app?.close();
  server?.close();
  disk.remove();
});

const DIALOG = '//dialog[contains(., "Forgaya 99.0.0 is ready")]';

test('Forgaya asks about a newer version when it opens, and it can wait', async () => {
  await app.see(DIALOG);
  await app.takePicture('update-question');
  await app.press(`${DIALOG}//button[. = "Later"]`);

  await app.open('Settings');
  await app.see('//p[. = "Forgaya 99.0.0 is ready."]');
  await app.takePictures('update-settings');
});

test('a changed download is refused, and nothing is installed', async () => {
  finish = (response) => response.end(Buffer.alloc(installer.length - 50, 'x'));
  await app.press('//button[. = "Update now"]');

  expect(await app.text('//*[@role = "alert"]')).toContain('It was not installed.');
  await app.takePicture('update-refused');
  expect(readFileSync(program, 'utf8')).toBe('the old version');
});

// On Windows the program is not replaced here, because a real installer would run.
test.skipIf(process.platform === 'win32')(
  'the newer version is downloaded and installed, and Forgaya ends',
  async () => {
    let waiting: ServerResponse | undefined;
    finish = (response) => {
      waiting = response;
    };
    await app.press('//button[. = "Update now"]');
    await app.see('//p[starts-with(., "Downloading… ") and contains(., "%")]');
    await app.takePicture('update-download');
    expect(isRunning(app.program)).toBe(true);

    waiting?.end(installer.subarray(50));
    expect(await untilEnded(app.program)).toBe(true);
    expect(readFileSync(program).equals(installer)).toBe(true);
  },
);
