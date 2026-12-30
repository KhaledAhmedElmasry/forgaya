import { invoke } from '@tauri-apps/api/core';

// The same shapes are written in Rust in `src-tauri/src/messages`.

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
  /** The story worlds that the viewer has a series of, when there are more in them. */
  universes: Universe[];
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

export type Universe = {
  name: string;
  /** Those of the viewer. */
  series: TitleKey[];
  /** Those that came out and that the viewer does not have, oldest first. */
  missing: MissingPart[];
};

/** A movie of a set, or a series of a story world. */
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
  /** The file of its wide picture on this computer. */
  backdrop: string | null;
  /** What it is about, in a few sentences. */
  overview: string | null;
  state: MatchState;
  /** The name as it is in the files. */
  fileTitle: string;
  /** The time of its newest file, in milliseconds since 1970. */
  addedAt: number;
  /** The viewer took it out of Continue watching, and did not play it since. */
  isPutAway: boolean;
  /** Its number in TMDB, or `null` if it is not known there. */
  tmdbId: number | null;
};

/**
 * How Forgaya came to the name: not asked yet, found by the rules, picked by the
 * viewer, more than one that fits, none that fits, or the viewer kept their own.
 */
export type MatchState = 'waiting' | 'sure' | 'picked' | 'unsure' | 'notFound' | 'kept';

export type Movie = Title & {
  /** Its first file, which no other movie has. */
  path: string;
  minutes: number | null;
  watch: Watch;
  versions: Version[];
};

export type Series = Title & {
  /** The year it ended, or `null` while it goes on. */
  lastYear: number | null;
  seasons: Season[];
  /** The episode that Continue plays, or `null` when all is watched. */
  next: EpisodePlace | null;
  /** The seasons with episodes that came out and that the viewer does not have. */
  missing: MissingSeason[];
};

export type MissingSeason = {
  number: number;
  /** The viewer has nothing of this season. */
  isWhole: boolean;
  /** In their order, and never empty. */
  episodes: MissingEpisode[];
};

export type MissingEpisode = {
  number: number;
  title: string | null;
};

/** One copy of a movie or an episode. */
export type Version = {
  path: string;
  size: number;
};

/** How far the viewer is with a movie or an episode. */
export type Watch = {
  watched: boolean;
  /** Where to go on, or `null` before the start and after the end. */
  position: Position | null;
  /** The path of the copy that was played last. */
  version: string | null;
  /** Seconds since 1970, or 0 for what was never touched. */
  changedAt: number;
};

export type Position = {
  seconds: number;
  length: number;
};

/** An episode, by its season and by the first number that its file has. */
export type EpisodePlace = {
  season: number;
  episode: number;
};

/** What happens in an episode, in a few sentences. */
export type EpisodeOverview = EpisodePlace & {
  overview: string;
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
  title: string | null;
  /** The file of its picture on this computer. */
  still: string | null;
  minutes: number | null;
  watch: Watch;
  versions: Version[];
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
  | { kind: 'vlcMissing' }
  | { kind: 'vlcFailed'; details: string }
  | { kind: 'videoMissing'; path: string }
  | { kind: 'browserUnusable' }
  /** What the browser brought was too old, or was used already. */
  | { kind: 'signInTooLate' }
  /** In the words of TrackIt, and they can be empty. */
  | { kind: 'accountRefused'; details: string }
  | { kind: 'tooManyTries' }
  | { kind: 'trackitUnreachable' }
  | { kind: 'trackitNotReady' }
  | { kind: 'notYourPassword' }
  | { kind: 'noNewCodesYet' }
  | { kind: 'newCodesUnsure' }
  | { kind: 'trackitStrange'; details: string }
  /** This version was built without the key that updates are checked with. */
  | { kind: 'updatesOff' }
  | { kind: 'updatesUnreachable' }
  | { kind: 'updatesMissing' }
  | { kind: 'updatesStrange'; details: string }
  /** It does not come from the owner of Forgaya, or is another version than it says. */
  | { kind: 'updateNotSigned' }
  | { kind: 'noUpdate' }
  | { kind: 'videoIsPlaying' }
  | { kind: 'codesNotSaved' }
  | { kind: 'updateFailed'; details: string }
  /** Not from the library: something in the app itself is broken. */
  | { kind: 'fault'; details: string };

/** The library as it was at the last check, or `null` before folders are chosen. */
export const loadLibrary = () => invoke<Library | null>('library');

/**
 * What happens in the episodes of a series, where that is known. The library leaves it
 * out, because it would be most of it.
 */
export const loadOverviews = (series: TitleKey) =>
  invoke<EpisodeOverview[]>('episode_overviews', { series });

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
