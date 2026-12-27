import type { Episode, Season, Series } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { useText } from '@/shared/text';

/** The specials are not a season of the story, so they come last. */
const SPECIALS = 0;

export const isSpecials = ({ number }: Pick<Season, 'number'>) => number === SPECIALS;

export const inOrder = (seasons: Season[]): Season[] => [
  ...seasons.filter((season) => !isSpecials(season)),
  ...seasons.filter(isSpecials),
];

export const episodesOf = ({ seasons }: Series): Episode[] =>
  seasons.flatMap(({ episodes }) => episodes);

/** One file can hold several episodes. */
export const countEpisodes = (episodes: Episode[]) =>
  episodes.reduce((count, { first, last }) => count + last - first + 1, 0);

export const isAllWatched = (series: Series) => {
  const episodes = episodesOf(series);
  return episodes.length > 0 && episodes.every(({ watch }) => watch.watched);
};

export const videoOf = (
  { key }: Series,
  season: number,
  { first }: Episode,
): VideoKey => ({ title: key, episode: { season, episode: first } });

/** `4`, or `3–4` for a file with two. */
export const numbersOf = ({ first, last }: Episode) =>
  first === last ? `${first}` : `${first}–${last}`;

/** Names the place of an episode for the viewer. */
export function usePlaceWords() {
  const { t } = useText();

  return {
    /** `S2 E4` */
    short: (season: number, episode: Episode) => {
      const numbers = numbersOf(episode);
      return season === SPECIALS
        ? t('episode.shortSpecial', { numbers })
        : t('episode.short', { season, numbers });
    },

    /** `Season 2, episode 4` */
    long: (season: number, episode: Episode) => {
      const words = { count: countEpisodes([episode]), numbers: numbersOf(episode) };
      return season === SPECIALS
        ? t('episode.longSpecial', words)
        : t('episode.long', { ...words, season });
    },
  };
}
