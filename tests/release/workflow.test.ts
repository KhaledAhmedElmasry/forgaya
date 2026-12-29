import { readFileSync } from 'node:fs';
import { expect, test } from 'vitest';

const read = (name: string) => readFileSync(`.github/workflows/${name}.yml`, 'utf8');
const release = read('release');

/** One job of the release, from its name to the next one. */
const job = (name: string) =>
  release.split(/\n {2}(?=\w+:\n)/).find((part) => part.startsWith(`${name}:`)) ?? '';

test('only a push to main makes a release', () => {
  expect(release).toMatch(/\non:\n {2}push:\n {4}branches: \[main\]\n\npermissions:/);
});

// If the job that builds could be changed by a library, it still could not publish.
test('the job with the signing key can not publish, and the one that publishes has no key', () => {
  expect(job('installer')).toContain('secrets.TAURI_SIGNING_PRIVATE_KEY');
  expect(job('installer')).toContain('environment: release');
  expect(job('installer')).not.toContain('contents: write');
  expect(job('publish')).toContain('contents: write');
  expect(job('publish')).not.toContain('secrets.');
});

test('nothing is released before every test has passed', () => {
  expect(job('test')).toContain('uses: ./.github/workflows/ci.yml');
  expect(job('installer')).toContain('needs: test');
  expect(job('publish')).toContain('needs: [version, installer]');
});

test.each(['ci', 'release'])('%s never runs on a personal computer', (name) => {
  const file = read(name);
  expect(file).not.toContain('self-hosted');
  expect(file).not.toContain('pull_request_target');
  for (const [, version] of file.matchAll(/uses: [\w-]+\/[\w-]+@(\S+)/g)) {
    expect(version).toMatch(/^[0-9a-f]{40}$/);
  }
});
