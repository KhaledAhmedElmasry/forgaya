import type { Series } from '@/shared/bridge/library';
import { countEpisodes, episodesOf, isSpecials } from '@/shared/library/episodes';
import { useMissingWords } from '@/shared/library/missing';
import { useText } from '@/shared/text';

/**
 * `2021 to 2024, 3 seasons, 26 episodes, 1 season missing`, or with how far the viewer is in
 * place of the episodes: `2021 to 2024, 3 seasons, 4 of 26 watched`.
 */
export function useSeriesFacts() {
  const { t } = useText();
  const missingWords = useMissingWords();

  const holdsOf = (seasons: number, episodes: number, watched: number | null) => {
    if (seasons > 0 && episodes === 0) {
      return t('series.holdsZips', { seasons });
    }
    if (watched !== null && episodes > 0) {
      return seasons === 0
        ? t('series.watched', { watched, all: episodes })
        : t('series.holdsWatched', { seasons, watched, all: episodes });
    }
    return seasons === 0
      ? t('count.episodes', { count: episodes })
      : t('series.holds', { seasons, episodes });
  };

  const yearsAndHolds = (series: Series, watched: number | null) => {
    const { year, lastYear } = series;
    const seasons = series.seasons.filter((season) => !isSpecials(season)).length;
    const holds = holdsOf(seasons, countEpisodes(episodesOf(series)), watched);
    if (year === null) {
      return holds;
    }
    const years =
      lastYear === null || lastYear === year
        ? year
        : t('series.years', { from: year, to: lastYear });
    return `${years}, ${holds}`;
  };

  return (series: Series, watched: number | null = null) => {
    const missing = missingWords.all(series);
    const facts = yearsAndHolds(series, watched);
    return missing === null ? facts : t('series.withMissing', { facts, missing });
  };
}
