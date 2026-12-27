import { mockConvertFileSrc, mockIPC } from '@tauri-apps/api/mocks';
import type {
  Library,
  LibraryCheck,
  MissingPart,
  Movie,
  MovieCard,
  Series,
  Title,
} from '@/shared/bridge/library';

type Answer = (args: unknown) => unknown;

/** An app that was just installed: it runs, and no folders are chosen. */
const NEW_APP: Record<string, Answer> = {
  'plugin:app|version': () => '9.8.7',
  library: () => null,
  has_tmdb_key: () => false,
};

/**
 * The Rust side of the app does not run in these tests, so its answers are given
 * here. An answer that throws is a problem that Rust reports.
 */
export function rustAnswers(answers: Record<string, Answer> = {}) {
  const all = { ...NEW_APP, ...answers };
  const asked: { command: string; args: unknown }[] = [];

  mockConvertFileSrc('windows');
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

type Known = Partial<Pick<Title, 'fileTitle' | 'poster' | 'state'>>;

function madeUpTitle(
  kind: 'movie' | 'series',
  title: string,
  year: number | null,
  known: Known,
): Title {
  const name = (known.fileTitle ?? title).toLowerCase().replaceAll(' ', '');
  return {
    key: { kind, name, year },
    title,
    year,
    poster: null,
    state: 'waiting',
    fileTitle: title,
    ...known,
  };
}

export function movie(title: string, year: number | null, known: Known = {}): Movie {
  return { ...madeUpTitle('movie', title, year, known), path: `${title}.mkv` };
}

export function series(
  title: string,
  year: number | null,
  seasons: Series['seasons'],
  known: Known = {},
): Series {
  return { ...madeUpTitle('series', title, year, known), seasons };
}

export function set(
  name: string,
  movies: Movie[],
  missing: MissingPart[] = [],
): MovieCard {
  return { set: { id: `folder ${name}`, name, poster: null, movies, missing } };
}

export function season(number: number, episodes: number[], zips = 0) {
  return {
    number,
    episodes: episodes.map((episode) => ({ first: episode, last: episode })),
    zips,
  };
}
