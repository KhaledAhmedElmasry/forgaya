import type { Series } from '@/shared/bridge/library';
import { countEpisodes, episodesOf, isSpecials } from '@/shared/library/episodes';
import { useMissingWords } from '@/shared/library/missing';
import { useText } from '@/shared/text';

/** `2021 to 2024, 3 seasons, 26 episodes, 1 season missing` */
export function useSeriesFacts() {
  const { t } = useText();
  const missingWords = useMissingWords();

  const holdsOf = (seasons: number, episodes: number) => {
    if (seasons === 0) {
      return t('count.episodes', { count: episodes });
    }
    return episodes === 0
      ? t('series.holdsZips', { seasons })
      : t('series.holds', { seasons, episodes });
  };

  const yearsAndHolds = (series: Series) => {
    const { year, lastYear } = series;
    const seasons = series.seasons.filter((season) => !isSpecials(season)).length;
    const holds = holdsOf(seasons, countEpisodes(episodesOf(series)));
    if (year === null) {
      return holds;
    }
    const years =
      lastYear === null || lastYear === year
        ? year
        : t('series.years', { from: year, to: lastYear });
    return `${years}, ${holds}`;
  };

  return (series: Series) => {
    const missing = missingWords.all(series);
    const facts = yearsAndHolds(series);
    return missing === null ? facts : t('series.withMissing', { facts, missing });
  };
}
