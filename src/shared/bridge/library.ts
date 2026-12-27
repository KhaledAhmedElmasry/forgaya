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
  movies: Movie[];
  series: Series[];
  unclear: UnclearFile[];
};

export type Movie = {
  /** Its first file, which no other movie has. */
  path: string;
  title: string;
  year: number | null;
  /** The set it belongs to, when its folder holds several movies. */
  collection: string | null;
};

export type Series = {
  title: string;
  year: number | null;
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
