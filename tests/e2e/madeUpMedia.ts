import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';

const episodes = (count: number, name: (episode: string) => string) =>
  Array.from({ length: count }, (_, index) => name(`${index + 1}`.padStart(2, '0')));

/** Titles that do not exist, named in the messy ways that real files are. */
const FILES = [
  'Films/A Thousand Kites (2014).mkv',
  'Films/Copper.Tide.1999.1080p.BluRay.x264-MADEUP.mp4',
  'Films/Foggy Harbor (2008) [1080p]/Foggy.Harbor.2008.1080p.BluRay.mp4',
  'Films/Foggy Harbor (2008) [1080p]/Foggy.Harbor.2008.srt',
  'Films/Foggy Harbor (2008) [1080p]/poster.jpg',
  'Films/Glass Orchard (2021)/Glass Orchard (2021).mkv',
  'Films/Glass Orchard (2021)/Subs/English.srt',
  'Films/Letters.to.Nobody.2017.720p.WEB-DL/Letters.to.Nobody.2017.720p.WEB-DL.mkv',
  'Films/Paper Lantern Collection/Paper Lantern (2001).mkv',
  'Films/Paper Lantern Collection/Paper Lantern II (2004).mkv',
  'Films/Paper Lantern Collection/Paper Lantern Returns (2009).mkv',
  'Films/Quiet Engines (1987).avi',
  'Films/The Last Ferry (2019).mkv',
  'Films/The Night Bakery (2023)/The Night Bakery (2023) 2160p.mkv',
  'Films/Twelve Violins (1995).mp4',
  'Films/Under the Marble Bridge (2012).mkv',
  ...episodes(8, (e) => `Shows/Northern Lights/Season 1/Northern.Lights.S01E${e}.mkv`),
  ...episodes(6, (e) => `Shows/Northern Lights/Season 2/Northern.Lights.S02E${e}.mkv`),
  ...episodes(10, (e) => `Shows/The Clockmakers/S01/1x${e} The Clockmakers.mp4`),
  'Shows/The Clockmakers/S01/a scene with no number.mp4',
  ...episodes(
    3,
    (e) => `Shows/Tide Pool (2020)/Tide Pool S01E${e}/Tide Pool S01E${e}.mkv`,
  ),
  'Shows/Old Riders/Old Riders (2008) S01 1080p.zip',
  'Shows/Old Riders/Old Riders (2008) S02 1080p.zip',
  'Other/notes.txt',
];

/** As large as a zip with videos in it must be. It takes no room on the disk. */
const ZIP_SIZE = 60 * 1024 * 1024;

export function makeMedia(folder: string) {
  for (const file of FILES) {
    const path = join(folder, file);
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(path, file.endsWith('.zip') ? Buffer.alloc(ZIP_SIZE) : '');
  }
}
