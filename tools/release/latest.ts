import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { checkSignature } from './signature.ts';

const RELEASES = 'https://github.com/KhaledAhmedElmasry/forgaya/releases/download';

type Release = {
  /** Has the installer and its signature, and gets `latest.json`. */
  folder: string;
  version: string;
  /** The one in `tauri.conf.json`, which installed apps check with. */
  publicKey: string;
};

/**
 * Writes the file that installed apps read to learn of this version. It throws when they
 * would refuse the installer, because then it must not be released.
 */
export function writeLatest({ folder, version, publicKey }: Release) {
  if (publicKey === '') {
    throw new Error('src-tauri/tauri.conf.json has no public key. See docs/ci.md');
  }
  const name = `Forgaya_${version}_x64-setup.exe`;
  const path = join(folder, name);
  for (const file of [path, `${path}.sig`]) {
    if (!existsSync(file)) {
      throw new Error(`${file} is not there`);
    }
  }
  const signature = readFileSync(`${path}.sig`, 'utf8');
  checkSignature(readFileSync(path), signature, publicKey, version);

  const platforms = {
    'windows-x86_64': { signature, url: `${RELEASES}/v${version}/${name}` },
  };
  writeFileSync(
    join(folder, 'latest.json'),
    `${JSON.stringify({ version, platforms }, null, 2)}\n`,
  );
}

const readJson = (path: string) => JSON.parse(readFileSync(path, 'utf8'));

// `node tools/release/latest.ts <folder>`, in the release workflow.
const [, program, folder] = process.argv;
if (program?.endsWith('latest.ts') && folder !== undefined) {
  writeLatest({
    folder,
    version: readJson('package.json').version,
    publicKey: readJson('src-tauri/tauri.conf.json').plugins.updater.pubkey,
  });
}
