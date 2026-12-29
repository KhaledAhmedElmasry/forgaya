import { createHash, createPublicKey, verify } from 'node:crypto';

/** What stands before the 32 bytes of an Ed25519 key, so that Node can read it. */
const KEY_START = Buffer.from('302a300506032b6570032100', 'hex');
const NOTE_START = 'trusted comment: ';

/**
 * Checks a signature of `tauri signer`, which has the format of minisign, the same way
 * as an installed app will. It throws when that app would refuse the file.
 *
 * https://jedisct1.github.io/minisign/#signature-format
 */
export function checkSignature(
  file: Buffer,
  signature: string,
  publicKey: string,
  version: string,
) {
  const key = bytesOf(linesOf(publicKey)[1]);
  const [, signed, noteLine = '', signedNote] = linesOf(signature);
  const start = bytesOf(signed);
  const signedFile = start.subarray(10);
  const note = noteLine.slice(NOTE_START.length);

  if (!start.subarray(2, 10).equals(key.subarray(2, 10))) {
    throw new Error('The installer was signed with another key than the one in the app');
  }
  const pair = createPublicKey({
    key: Buffer.concat([KEY_START, key.subarray(10)]),
    format: 'der',
    type: 'spki',
  });
  const hash = createHash('blake2b512').update(file).digest();
  const all = Buffer.concat([signedFile, Buffer.from(note)]);
  const fits =
    verify(null, hash, pair, signedFile) && verify(null, all, pair, bytesOf(signedNote));
  if (!fits) {
    throw new Error('The signature does not fit the installer');
  }
  if (!note.split('\t').includes(`version:${version}`)) {
    throw new Error(`The installer was not signed as ${version}`);
  }
}

const bytesOf = (text = '') => Buffer.from(text, 'base64');
const linesOf = (text: string) => bytesOf(text).toString().split('\n');
