import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterEach, beforeEach, expect, test } from 'vitest';
import settings from '../../src-tauri/tauri.conf.json';
import { writeLatest } from '../../tools/release/latest';

// A made-up installer that is signed as 99.0.0. Nobody has the key any more.
const installer = readFileSync('tests/setup/update/installer');
const signature = readFileSync('tests/setup/update/signature', 'utf8');
const publicKey = readFileSync('tests/setup/update/public-key', 'utf8');

const NAME = 'Forgaya_99.0.0_x64-setup.exe';
let folder: string;

beforeEach(() => {
  folder = mkdtempSync(join(tmpdir(), 'forgaya-release-'));
  writeFileSync(join(folder, NAME), installer);
  writeFileSync(join(folder, `${NAME}.sig`), signature);
});
afterEach(() => rmSync(folder, { recursive: true }));

const write = (version = '99.0.0', key = publicKey) =>
  writeLatest({ folder, version, publicKey: key });

test('latest.json tells installed apps where the new version is', () => {
  write();

  const latest = JSON.parse(readFileSync(join(folder, 'latest.json'), 'utf8'));
  expect(latest).toEqual({
    version: '99.0.0',
    platforms: {
      'windows-x86_64': {
        signature,
        url: `https://github.com/KhaledAhmedElmasry/forgaya/releases/download/v99.0.0/${NAME}`,
      },
    },
  });
});

test('its address is in the place where the app looks for it', () => {
  write();

  const [address] = settings.plugins.updater.endpoints;
  const { url } = JSON.parse(readFileSync(join(folder, 'latest.json'), 'utf8')).platforms[
    'windows-x86_64'
  ];
  expect(address).toBe(
    'https://github.com/KhaledAhmedElmasry/forgaya/releases/latest/download/latest.json',
  );
  expect(url.startsWith(address?.split('/latest/')[0])).toBe(true);
});

// Installed apps would refuse it, and nobody would see why.
test('a file that changed after it was signed is not released', () => {
  writeFileSync(join(folder, NAME), Buffer.concat([installer, Buffer.from('!')]));

  expect(() => write()).toThrow('The signature does not fit the installer');
});

test('a changed note in the signature is not released', () => {
  const lines = Buffer.from(signature, 'base64').toString().split('\n');
  lines[2] = `${lines[2]?.replace('99.0.0', '99.0.1')}`;
  writeFileSync(
    join(folder, `${NAME}.sig`),
    Buffer.from(lines.join('\n')).toString('base64'),
  );

  expect(() => write()).toThrow('The signature does not fit the installer');
});

test('an installer that was signed with another key is not released', () => {
  const [note, key] = Buffer.from(publicKey, 'base64').toString().split('\n');
  const other = Buffer.from(key ?? '', 'base64');
  other[5] = (other[5] ?? 0) ^ 1;
  const text = `${note}\n${other.toString('base64')}\n`;

  expect(() => write('99.0.0', Buffer.from(text).toString('base64'))).toThrow(
    'The installer was signed with another key',
  );
});

test('nothing is released before the app has a public key', () => {
  expect(() => write('99.0.0', '')).toThrow('tauri.conf.json has no public key');
});

test('an installer that was signed as another version is not released', () => {
  writeFileSync(join(folder, 'Forgaya_99.0.1_x64-setup.exe'), installer);
  writeFileSync(join(folder, 'Forgaya_99.0.1_x64-setup.exe.sig'), signature);

  expect(() => write('99.0.1')).toThrow('The installer was not signed as 99.0.1');
});

test('an installer that is missing is named', () => {
  expect(() => write('1.2.3')).toThrow('Forgaya_1.2.3_x64-setup.exe');
});
