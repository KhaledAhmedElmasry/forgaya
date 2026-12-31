import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';
import { chooseFiles, toNotices } from '../../tools/release/licenses';

const part = (name: string, license: string, texts: string[]) => ({
  name,
  version: '1.0.0',
  license,
  texts,
});

test('parts with the same words share them, and every part is named', () => {
  const notices = toNotices([
    part('wick', 'MIT', ['Copyright A\nYou may use it.\n']),
    part('ember', 'MIT', ['Copyright A\r\nYou may use it.']),
    part('lantern', 'Zlib', ['Copyright B']),
  ]);

  expect(notices.match(/You may use it\./g)).toHaveLength(1);
  expect(notices).toContain(
    'ember 1.0.0 (MIT)\nwick 1.0.0 (MIT)\n\nCopyright A\nYou may',
  );
  expect(notices).toContain('lantern 1.0.0 (Zlib)\n\nCopyright B');
});

test('a part without words of its own points to where they are', () => {
  const notices = toNotices([part('wick', 'MIT', [])]);

  expect(notices).toContain('wick 1.0.0 (MIT)\n\nIts files hold no text of the license.');
  expect(notices).toContain('https://spdx.org/licenses/MIT.html');
});

test('of licenses to choose from it is the MIT one, and otherwise all of them', () => {
  const files = ['Cargo.toml', 'LICENSE-APACHE', 'LICENSE-MIT', 'NOTICE', 'src'];

  expect(chooseFiles(files, 'MIT OR Apache-2.0')).toEqual(['LICENSE-MIT']);
  expect(chooseFiles(files, 'Apache-2.0/MIT')).toEqual(['LICENSE-MIT']);
  expect(chooseFiles(files, 'MIT AND Apache-2.0')).toEqual([
    'LICENSE-APACHE',
    'LICENSE-MIT',
    'NOTICE',
  ]);
  expect(chooseFiles(['LICENSE', 'a.rs'], 'MIT OR Zlib')).toEqual(['LICENSE']);
});

test('the fonts are parts of the app, so the list has them', () => {
  const styles = readFileSync('src/styles/base.css', 'utf8');
  const fonts = [...styles.matchAll(/@import "(@fontsource[^/]*\/[^/]+)\//g)].map(
    ([, name]) => name,
  );
  const { dependencies } = JSON.parse(readFileSync('package.json', 'utf8'));

  // What is only a `devDependency` is not listed.
  expect(fonts).toHaveLength(2);
  expect(Object.keys(dependencies)).toEqual(expect.arrayContaining(fonts));
});
