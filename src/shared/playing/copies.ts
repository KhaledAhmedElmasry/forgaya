import type { Version } from '@/shared/bridge/library';

const QUALITY =
  /(?<![a-z0-9])(?:(4320|2160|1440|1080|720|576|480)([pi])|4k|uhd)(?![a-z0-9])/i;

/** The folders that lead to a file, and its name as the last. */
const partsOf = (path: string) => path.split(/[\\/]/);

/** The quality that the name of a copy says, such as `1080p`, or else its folder. */
export function qualityOf(path: string) {
  const [file = path, folder = ''] = partsOf(path).reverse();
  const found = QUALITY.exec(file) ?? QUALITY.exec(folder);
  if (found === null) {
    return null;
  }
  const [, lines, scan = ''] = found;
  return lines === undefined || lines === '2160' ? '4K' : lines + scan.toLowerCase();
}

/** The file name, with as many of its folders as it takes to tell the copies apart. */
export function nameOfCopy(path: string, all: Version[]) {
  const end = (of: string, length: number) => partsOf(of).slice(-length).join('\\');
  const lengths = partsOf(path).map((_, index) => index + 1);
  const enough = lengths.find(
    (length) =>
      all.filter((copy) => end(copy.path, length) === end(path, length)).length === 1,
  );
  return end(path, enough ?? lengths.length);
}
