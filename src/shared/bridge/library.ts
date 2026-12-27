import { invoke } from '@tauri-apps/api/core';

// The same shapes are written in Rust in `src-tauri/src/messages.rs`.

/** A main folder, and the names of the two folders in it. */
export type LibraryFolders = {
  main: string;
  movies: string;
  series: string;
};

export type Library = {
  folders: LibraryFolders;
  movies: MovieCard[];
  series: Series[];
  unclear: UnclearFile[];
};

/** One card on the shelf: a movie, or a whole set of them. */
export type MovieCard = { movie: Movie } | { set: MovieSet };

export type MovieSet = {
  id: string;
  name: string;
  poster: string | null;
  /** Oldest first. */
  movies: Movie[];
  /** The parts that came out and that the viewer does not have, oldest first. */
  missing: MissingPart[];
};

export type MissingPart = {
  title: string;
  year: number | null;
  poster: string | null;
};

export type TitleKind = 'movie' | 'series';

/** Tells the titles of the viewer apart. */
export type TitleKey = {
  kind: TitleKind;
  name: string;
  year: number | null;
};

export type Title = {
  key: TitleKey;
  /** The real name if it is known, or else the one of the files. */
  title: string;
  year: number | null;
  /** The file of its poster on this computer. */
  poster: string | null;
  state: MatchState;
  /** The name as it is in the files. */
  fileTitle: string;
};

/**
 * How Forgaya came to the name: not asked yet, found by the rules, picked by the
 * viewer, more than one that fits, none that fits, or the viewer kept their own.
 */
export type MatchState = 'waiting' | 'sure' | 'picked' | 'unsure' | 'notFound' | 'kept';

export type Movie = Title & {
  /** Its first file, which no other movie has. */
  path: string;
};

export type Series = Title & {
  seasons: Season[];
};

export type Season = {
  /** 0 is for the specials. */
  number: number;
  episodes: Episode[];
  /** How many zips it is in, when it is there only as zips. */
  zips: number;
};

/** One file can hold several episodes, from `first` to `last`. */
export type Episode = {
  first: number;
  last: number;
};

export type UnclearFile = {
  path: string;
  reason: 'noTitle' | 'besideMovie' | 'noEpisode' | 'noSeason' | 'disc' | 'zipped';
};

export type PickedFolder = {
  path: string;
  subfolders: string[];
};

export type LibraryCheck = {
  added: number;
  changed: number;
  removed: number;
  /** The folders and files that could not be read. */
  unreadable: string[];
  milliseconds: number;
};

export type Problem =
  | { kind: 'folderMissing'; path: string }
  | { kind: 'folderUnreadable'; path: string }
  | { kind: 'sameFolder' }
  | { kind: 'noFolders' }
  | { kind: 'savedDataUnusable'; details: string }
  | { kind: 'noKey' }
  | { kind: 'keyRefused' }
  | { kind: 'keyStoreUnusable'; details: string }
  | { kind: 'tmdbUnreachable' }
  | { kind: 'tmdbStrange'; details: string }
  /** Not from the library: something in the app itself is broken. */
  | { kind: 'fault'; details: string };

/** The library as it was at the last check, or `null` before folders are chosen. */
export const loadLibrary = () => invoke<Library | null>('library');

/** Opens the folder window of Windows. The answer is `null` if it was closed. */
export const pickMainFolder = (title: string) =>
  invoke<PickedFolder | null>('pick_main_folder', { title });

export const chooseFolders = (folders: LibraryFolders) =>
  invoke<void>('choose_folders', { folders });

/** Looks in the folders again and saves what is different. */
export const checkLibrary = () => invoke<LibraryCheck>('check_library');

/** Rust reports a problem by throwing it. Anything else thrown is a fault in the app. */
export function problemFrom(thrown: unknown): Problem {
  if (typeof thrown === 'object' && thrown !== null && 'kind' in thrown) {
    return thrown as Problem;
  }
  return { kind: 'fault', details: String(thrown) };
}
