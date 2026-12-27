import { execFileSync } from 'node:child_process';
import { readdirSync, readFileSync } from 'node:fs';
import { setTimeout as wait } from 'node:timers/promises';

export type Program = {
  pid: number;
  /** What it was started with, one after the other. */
  words: string;
};

const LIST_ON_WINDOWS =
  'Get-CimInstance Win32_Process | Select-Object ProcessId, CommandLine | ConvertTo-Json -Compress';

/** Every program that runs on this computer now. */
export function programs(): Program[] {
  if (process.platform === 'win32') {
    const list = execFileSync('powershell', ['-NoProfile', '-Command', LIST_ON_WINDOWS], {
      encoding: 'utf8',
      maxBuffer: 64 * 1024 * 1024,
    });
    return (JSON.parse(list) as { ProcessId: number; CommandLine: string | null }[]).map(
      ({ ProcessId, CommandLine }) => ({
        pid: ProcessId,
        // Windows puts the path of the program in quotes, and Linux does not.
        words: (CommandLine ?? '').replace(/^"/, ''),
      }),
    );
  }
  return readdirSync('/proc')
    .filter((name) => /^\d+$/.test(name))
    .map((pid) => ({ pid: Number(pid), words: wordsOf(pid) }));
}

function wordsOf(pid: string) {
  try {
    return readFileSync(`/proc/${pid}/cmdline`, 'utf8').replaceAll('\0', ' ').trim();
  } catch {
    // It ended while this looked.
    return '';
  }
}

/** One that has ended, but whose parent has not noticed yet, has no words any more. */
export const isRunning = ({ pid }: Program) =>
  programs().some((program) => program.pid === pid && program.words !== '');

/** Waits until a program has ended. The answer is whether it did, in this time. */
export async function untilEnded(program: Program, milliseconds = 10_000) {
  const end = Date.now() + milliseconds;
  while (Date.now() < end) {
    if (!isRunning(program)) {
      return true;
    }
    await wait(100);
  }
  return !isRunning(program);
}

const WINDOWS_OF = 'tests/e2e/appWindows.py';

/** Whether a program has a window that the viewer sees. */
export function hasWindow({ pid }: Program) {
  const count =
    process.platform === 'win32'
      ? execFileSync('powershell', [
          ...['-NoProfile', '-Command'],
          `[int]((Get-Process -Id ${pid}).MainWindowHandle -ne 0)`,
        ])
      : execFileSync('python3', [WINDOWS_OF, 'count', `${pid}`]);
  return Number(count.toString()) > 0;
}

/** Asks a window to close, as pressing its X does. The program can still say no. */
export function pressClose({ pid }: Program) {
  if (process.platform === 'win32') {
    // Without `/F` this only sends the message that the X sends.
    execFileSync('taskkill', ['/PID', `${pid}`], { stdio: 'ignore' });
  } else {
    execFileSync('python3', [WINDOWS_OF, 'close', `${pid}`]);
  }
}
