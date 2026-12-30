import type { Movie, Series, TitleKey } from '@/shared/bridge/library';
import { episodesOf, isAllWatched, isTouched } from '../episodes';

type Any = Movie | Series;

export type Reason = 'new' | 'started' | 'again';

export function reasonFor(title: Any): Reason {
  if ('seasons' in title ? isAllWatched(title) : title.watch.watched) {
    return 'again';
  }
  const videos = 'seasons' in title ? episodesOf(title) : [title];
  return videos.some(isTouched) ? 'started' : 'new';
}

/**
 * The titles that can stand on top of a shelf, in an order that `seed` decides. They are
 * those that the viewer never started, or else all. One with a wide picture comes before
 * any without.
 */
export function offersFrom<Title extends Any>(titles: Title[], seed: number): Title[] {
  const playable = titles.filter((title) => !('seasons' in title) || hasEpisodes(title));
  const untouched = playable.filter((title) => reasonFor(title) === 'new');
  const good = untouched.length > 0 ? untouched : playable;
  const withPicture = good.filter(({ backdrop }) => backdrop !== null);

  return (withPicture.length > 0 ? withPicture : good)
    .map((title) => ({ title, place: placeOf(title.key, seed) }))
    .sort((a, b) => a.place - b.place)
    .map(({ title }) => title);
}

const hasEpisodes = (series: Series) => episodesOf(series).length > 0;

/** The same title and seed always give the same number. */
function placeOf({ name, year }: TitleKey, seed: number) {
  let place = Math.floor(seed * 2 ** 31) ^ (year ?? 0);
  for (const letter of name) {
    place = Math.imul(place ^ (letter.codePointAt(0) ?? 0), 0x01000193);
  }
  return place >>> 0;
}
