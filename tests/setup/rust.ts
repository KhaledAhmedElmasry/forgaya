import { mockConvertFileSrc, mockIPC, mockWindows } from '@tauri-apps/api/mocks';
import type {
  Episode,
  Library,
  LibraryCheck,
  MissingPart,
  Movie,
  MovieCard,
  Series,
  Title,
  Watch,
} from '@/shared/bridge/library';
import type { News } from '@/shared/bridge/news';

type Answer = (args: unknown) => unknown;

/** As without an account. */
export const NO_NEWS: News = {
  canNotify: false,
  unread: 0,
  notices: [],
  switches: [],
  isOnDesktop: true,
};

/** The bar of the window asks this on every page. */
const IS_MAXIMIZED = 'plugin:window|is_maximized';

/** An app that was just installed: it runs, and no folders are chosen. */
const NEW_APP: Record<string, Answer> = {
  'plugin:app|version': () => '9.8.7',
  [IS_MAXIMIZED]: () => false,
  library: () => null,
  has_tmdb_key: () => false,
  follow_account: () => ({ state: 'signedOut', hasEnded: false }),
  news: () => NO_NEWS,
  episode_overviews: () => [],
  codes_are_saved: () => undefined,
  look_for_update: () => null,
};

/**
 * The Rust side of the app does not run in these tests, so its answers are given
 * here. An answer that throws is a problem that Rust reports.
 */
export function rustAnswers(answers: Record<string, Answer> = {}) {
  const all = { ...NEW_APP, ...answers };
  const asked: { command: string; args: unknown }[] = [];

  mockWindows('main');
  mockConvertFileSrc('windows');
  mockIPC((command, args) => {
    if (command !== IS_MAXIMIZED) {
      asked.push({ command, args });
    }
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
    universes: [],
    unclear: [],
    ...parts,
  };
}

type Known = Partial<Omit<Title, 'key' | 'title' | 'year'>>;

/** What was never played. */
export const UNTOUCHED: Watch = {
  watched: false,
  position: null,
  version: null,
  changedAt: 0,
};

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
    backdrop: null,
    overview: null,
    addedAt: 0,
    isPutAway: false,
    tmdbId: null,
    state: 'waiting',
    fileTitle: title,
    ...known,
  };
}

export function movie(
  title: string,
  year: number | null,
  known: Known & Partial<Movie> = {},
): Movie {
  const path = `${title}.mkv`;
  return {
    path,
    minutes: null,
    watch: UNTOUCHED,
    versions: [{ path, size: 1_000_000_000 }],
    ...madeUpTitle('movie', title, year, known),
  };
}

export function series(
  title: string,
  year: number | null,
  seasons: Series['seasons'],
  known: Known & Partial<Series> = {},
): Series {
  return {
    lastYear: null,
    next: null,
    missing: [],
    ...madeUpTitle('series', title, year, known),
    seasons,
  };
}

export function set(
  name: string,
  movies: Movie[],
  missing: MissingPart[] = [],
): MovieCard {
  return { set: { id: `folder ${name}`, name, poster: null, movies, missing } };
}

export function episode(first: number, known: Partial<Episode> = {}): Episode {
  return {
    first,
    last: first,
    title: null,
    still: null,
    minutes: null,
    watch: UNTOUCHED,
    versions: [{ path: `Episode ${first}.mkv`, size: 1_000_000_000 }],
    ...known,
  };
}

export function season(number: number, episodes: number[], zips = 0) {
  return {
    number,
    episodes: episodes.map((number) => episode(number)),
    zips,
  };
}
