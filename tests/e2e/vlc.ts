import { execFileSync, spawnSync } from 'node:child_process';
import {
  chmodSync,
  chownSync,
  copyFileSync,
  existsSync,
  mkdirSync,
  mkdtempSync,
  writeFileSync,
} from 'node:fs';
import { delimiter, dirname, join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';
import { isRunning, type Program, pressClose, programs, untilEnded } from './processes';

const IS_WINDOWS = process.platform === 'win32';
/** The user that owns nothing on Linux. */
const NOBODY = 65534;

const isThere = (program: string) => spawnSync(program, ['-version']).error === undefined;

function findVlc() {
  const folders = IS_WINDOWS
    ? [process.env.ProgramFiles, process.env['ProgramFiles(x86)']].map((folder) =>
        join(folder ?? '', 'VideoLAN', 'VLC'),
      )
    : (process.env.PATH ?? '').split(delimiter);
  return folders
    .map((folder) => join(folder, IS_WINDOWS ? 'vlc.exe' : 'vlc'))
    .find((program) => existsSync(program));
}

/** What these tests need and this computer does not have, or `null` if all is there. */
export function missingForPlaying() {
  if (findVlc() === undefined) {
    return 'VLC is not installed';
  }
  if (!isThere('ffmpeg')) {
    return 'ffmpeg is not installed';
  }
  return !IS_WINDOWS && !isThere('python3') ? 'python3 is not installed' : null;
}

/**
 * The program for the app to open as VLC. That is VLC itself, but VLC refuses to run as
 * root. A test in a container often is root, so there it is a small script in `folder`
 * that becomes VLC under another user.
 */
export function vlcToOpen(folder: string) {
  const vlc = findVlc() ?? '';
  if (IS_WINDOWS || process.getuid?.() !== 0) {
    return vlc;
  }

  const home = mkdtempSync(join(folder, 'vlc-'));
  const screen = join(home, 'screen');
  if (process.env.XAUTHORITY) {
    copyFileSync(process.env.XAUTHORITY, screen);
    chownSync(screen, NOBODY, NOBODY);
  }
  chownSync(home, NOBODY, NOBODY);
  // The folder of the test is only for its owner, and the videos are in it.
  chmodSync(folder, 0o755);

  const program = join(folder, 'vlc');
  // `exec`, so the program that the app opened is VLC itself, and closing it closes VLC.
  writeFileSync(
    program,
    `#!/bin/sh
export HOME='${home}' XAUTHORITY='${screen}'
unset XDG_RUNTIME_DIR XDG_CONFIG_HOME DBUS_SESSION_BUS_ADDRESS
exec setpriv --reuid=${NOBODY} --regid=${NOBODY} --clear-groups \\
  '${vlc}' --aout=dummy --no-qt-privacy-ask "$@"
`,
  );
  chmodSync(program, 0o755);
  return program;
}

/** Makes a video of color bars, of so many seconds. */
export function makeVideo(file: string, seconds: number, ...more: string[]) {
  mkdirSync(dirname(file), { recursive: true });
  execFileSync('ffmpeg', [
    ...['-loglevel', 'error', '-y', '-f', 'lavfi'],
    ...['-i', 'smptebars=size=320x180:rate=5', '-t', `${seconds}`],
    ...['-pix_fmt', 'yuv420p', ...more, file],
  ]);
}

/** Makes a video that does not say how long it is: only its pictures, one by one. */
export const makeVideoWithoutLength = (file: string) =>
  makeVideo(file, 60, '-r', '25', '-c:v', 'mpeg2video', '-f', 'mpeg2video');

type Status = {
  state: string;
  time: number;
  length: number;
  information: { category: Record<string, Record<string, string>> };
};

/** The VLC that a video plays in, and what the viewer can do there. */
export type OpenVlc = {
  program: Program;
  status: () => Promise<Status>;
  /** Drags the bar to this second, and waits until VLC is there. */
  goTo: (second: number) => Promise<void>;
  /** The space bar: it stands still, or goes on. */
  pause: () => Promise<void>;
  /** Presses the X, and waits until VLC has ended. */
  close: () => Promise<void>;
  untilEnded: () => Promise<boolean>;
};

const portOf = (words: string) => /--http-port=(\d+)/.exec(words)?.[1];

/** Every VLC that plays this file, or something in this folder. */
export const playing = (file: string) =>
  programs().filter(({ words }) => words.includes(file) && portOf(words));

/** How many VLCs play something in this folder now. */
export const openIn = (folder: string) => playing(folder).length;

/**
 * Waits until VLC plays a file and says where it is. The app keeps the password of VLC to
 * itself, so this finds it in the words that VLC was started with.
 */
export async function vlcWith(file: string): Promise<OpenVlc> {
  const until = async <T>(what: string, look: () => T | Promise<T>) => {
    for (let tries = 0; tries < 75; tries += 1) {
      const found = await look();
      if (found) {
        return found;
      }
      await wait(200);
    }
    throw new Error(`VLC did not get there: ${what}`);
  };

  const program = await until(`open ${file}`, () => playing(file)[0]);
  const password = /--http-password=(\w+)/.exec(program.words)?.[1];
  const address = `http://127.0.0.1:${portOf(program.words)}/requests/status.json`;
  const ask = async (command = '') => {
    const answer = await fetch(address + command, {
      headers: { Authorization: `Basic ${btoa(`:${password}`)}` },
    });
    return (await answer.json()) as Status;
  };
  await until(`play ${file}`, async () => {
    const status = await ask().catch(() => null);
    // It says zero for a moment, before it goes to the place where it has to start. A
    // damaged video has no length and no place.
    return (
      status !== null &&
      'Stream 0' in (status.information?.category ?? {}) &&
      (status.length <= 0 || status.time > 0)
    );
  });

  return {
    program,
    status: () => ask(),
    goTo: async (second) => {
      await ask(`?command=seek&val=${second}`);
      await until(`go to ${second}`, async () => {
        const { time } = await ask();
        return time >= second && time < second + 5;
      });
    },
    pause: async () => {
      await ask('?command=pl_pause');
    },
    close: async () => {
      pressClose(program);
      if (!(await untilEnded(program))) {
        throw new Error('VLC did not close');
      }
    },
    untilEnded: () => untilEnded(program, 40_000),
  };
}

/** Closes what a failed test left open. */
export function closeAllIn(folder: string) {
  for (const program of playing(folder)) {
    if (isRunning(program)) {
      process.kill(program.pid, 'SIGKILL');
    }
  }
}
