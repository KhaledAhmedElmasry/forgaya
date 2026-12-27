import { Channel, convertFileSrc, invoke } from '@tauri-apps/api/core';
import type { TitleKey, TitleKind } from './library';

/** A title of TMDB that the viewer can pick. */
export type FoundTitle = {
  id: number;
  title: string;
  year: number | null;
  poster: string | null;
};

export type MatchProgress = {
  done: number;
  total: number;
};

/** The key itself is never sent to the screens. */
export const hasTmdbKey = () => invoke<boolean>('has_tmdb_key');

/** Saves the key if TMDB accepts it. */
export const saveTmdbKey = (key: string) => invoke<void>('save_tmdb_key', { key });

/** Removes the key, with everything that came from TMDB. */
export const forgetTmdbKey = () => invoke<void>('forget_tmdb_key');

/** Opens TMDB in the browser. The answer is whether the browser opened. */
export const openTmdbKeyPage = () => invoke<boolean>('open_tmdb_key_page');

/** Finds the names and posters that are not known yet. A new call ends the last. */
export function matchTitles(onProgress: (progress: MatchProgress) => void) {
  const progress = new Channel<MatchProgress>(onProgress);
  return invoke<MatchProgress>('match_titles', { progress });
}

export const searchTitles = (kind: TitleKind, text: string) =>
  invoke<FoundTitle[]>('search_titles', { kind, text });

export const pickTitle = (title: TitleKey, id: number) =>
  invoke<void>('pick_title', { title, id });

export const keepName = (title: TitleKey) => invoke<void>('keep_name', { title });

/** The address where the window can load a poster from this computer. */
export const posterAddress = (file: string) => convertFileSrc(file);
