import type { MissingSeason, Series } from '@/shared/bridge/library';
import { useText } from '@/shared/text';

/** The missing episodes of a season, if there are some. */
export const missingIn = ({ missing }: Series, season: number) =>
  missing.find(({ number }) => number === season);

/** Counts what is missing from a series. */
export function useMissingWords() {
  const { t } = useText();

  const count = (missing: MissingSeason[]) => ({
    seasons: missing.filter(({ isWhole }) => isWhole).length,
    // Those of a season that is missing count with it.
    episodes: missing.reduce(
      (sum, { isWhole, episodes }) => (isWhole ? sum : sum + episodes.length),
      0,
    ),
  });
  const seasonsOrEpisodes = (seasons: number, episodes: number) =>
    seasons > 0
      ? t('series.seasonsMissing', { count: seasons })
      : t('series.episodesMissing', { count: episodes });

  return {
    /** `1 season and 2 episodes missing`, or `null` when nothing is. */
    all: ({ missing }: Series) => {
      const { seasons, episodes } = count(missing);
      if (seasons > 0 && episodes > 0) {
        return t('series.bothMissing', { seasons, episodes });
      }
      return missing.length === 0 ? null : seasonsOrEpisodes(seasons, episodes);
    },

    /** Only what counts most, for a card: `1 season missing`. */
    short: ({ missing }: Series) => {
      const { seasons, episodes } = count(missing);
      return missing.length === 0 ? null : seasonsOrEpisodes(seasons, episodes);
    },
  };
}
