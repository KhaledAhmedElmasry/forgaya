import type { Version } from '@/shared/bridge/library';

const QUALITY =
  /(?<![a-z0-9])(?:(4320|2160|1440|1080|720|576|480)([pi])|4k|uhd)(?![a-z0-9])/i;

/** The name of the file, and before it the folder that it is in. */
function placeOf(path: string) {
  const [file = path, folder = ''] = path.split(/[\\/]/).reverse();
  return { file, folder };
}

/** The quality that the name of a copy says, such as `1080p`, or else its folder. */
export function qualityOf(path: string) {
  const { file, folder } = placeOf(path);
  const found = QUALITY.exec(file) ?? QUALITY.exec(folder);
  if (found === null) {
    return null;
  }
  const [, lines, scan = ''] = found;
  return lines === undefined || lines === '2160' ? '4K' : lines + scan.toLowerCase();
}

/** The file name, with its folder when another copy has the same name. */
export function nameOfCopy(path: string, all: Version[]) {
  const { file, folder } = placeOf(path);
  const isAlone = all.filter((copy) => placeOf(copy.path).file === file).length === 1;
  return isAlone ? file : `${folder}\\${file}`;
}
