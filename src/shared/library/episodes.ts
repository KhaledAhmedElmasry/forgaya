import type {
  Episode,
  EpisodePlace,
  Season,
  Series,
  Watch,
} from '@/shared/bridge/library';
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

/** Every episode with its season, in the order to watch them. The specials come last. */
export const placesOf = (series: Series) =>
  inOrder(series.seasons).flatMap((season) =>
    season.episodes.map((episode) => ({ season: season.number, episode })),
  );

/** One file can hold several episodes. */
export const countEpisodes = (episodes: Numbers[]) =>
  episodes.reduce((count, { first, last }) => count + last - first + 1, 0);

/** The episode at a place, if the library has it. */
export const episodeAt = ({ seasons }: Series, place: EpisodePlace | null) =>
  seasons
    .find(({ number }) => number === place?.season)
    ?.episodes.find(({ first }) => first === place?.episode);

/** Whether TMDB said anything about it. If not, there is no description to wait for. */
export const isKnown = ({ title, still, minutes }: Episode) =>
  title !== null || still !== null || minutes !== null;

/** The episode that Continue plays. */
export const nextOf = (series: Series) => episodeAt(series, series.next);

/** Watched, or left in the middle. A mark that was taken back leaves neither. */
export const isTouched = ({ watch }: { watch: Watch }) =>
  watch.watched || watch.position !== null;

export const isAllWatched = (series: Series) => {
  const episodes = episodesOf(series);
  return episodes.length > 0 && episodes.every(({ watch }) => watch.watched);
};

export const videoOf = (
  { key }: Series,
  season: number,
  { first }: Episode,
): VideoKey => ({ title: key, episode: { season, episode: first } });

type Numbers = Pick<Episode, 'first' | 'last'>;

/** `4`, or `3–4` for a file with two. */
export const numbersOf = ({ first, last }: Numbers) =>
  first === last ? `${first}` : `${first}–${last}`;

/** Names the place of an episode for the viewer. */
export function usePlaceWords() {
  const { t } = useText();

  return {
    /** `S2 E4` */
    short: (season: number, episode: Numbers) => {
      const numbers = numbersOf(episode);
      return season === SPECIALS
        ? t('episode.shortSpecial', { numbers })
        : t('episode.short', { season, numbers });
    },

    /** `Season 2, episode 4` */
    long: (season: number, episode: Numbers) => {
      const words = { count: countEpisodes([episode]), numbers: numbersOf(episode) };
      return season === SPECIALS
        ? t('episode.longSpecial', words)
        : t('episode.long', { ...words, season });
    },
  };
}
