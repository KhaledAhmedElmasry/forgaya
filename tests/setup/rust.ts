import { mockIPC } from '@tauri-apps/api/mocks';
import type { Library, LibraryCheck } from '@/shared/bridge/library';

type Answer = (args: unknown) => unknown;

/** An app that was just installed: it runs, and no folders are chosen. */
const NEW_APP: Record<string, Answer> = {
  'plugin:app|version': () => '9.8.7',
  library: () => null,
};

/**
 * The Rust side of the app does not run in these tests, so its answers are given
 * here. An answer that throws is a problem that Rust reports.
 */
export function rustAnswers(answers: Record<string, Answer> = {}) {
  const all = { ...NEW_APP, ...answers };
  const asked: { command: string; args: unknown }[] = [];

  mockIPC((command, args) => {
    asked.push({ command, args });
    const answer = all[command];
    if (answer === undefined) {
      throw new Error(`A test asked Rust for "${command}", which has no answer here`);
    }
    return answer(args);
  });

  return asked;
}

export const NOTHING_NEW: LibraryCheck = {
  added: 0,
  changed: 0,
  removed: 0,
  unreadable: [],
  milliseconds: 120,
};

export function madeUpLibrary(parts: Partial<Library> = {}): Library {
  return {
    folders: { main: 'D:\\Media', movies: 'Films', series: 'Shows' },
    movies: [],
    series: [],
    unclear: [],
    ...parts,
  };
}

export function movie(title: string, year: number | null, collection?: string) {
  return { path: `${title}.mkv`, title, year, collection: collection ?? null };
}

export function season(number: number, episodes: number[], zips = 0) {
  return {
    number,
    episodes: episodes.map((episode) => ({ first: episode, last: episode })),
    zips,
  };
}
