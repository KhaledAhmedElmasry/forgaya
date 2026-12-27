import { useId } from 'react';
import type { Season, Series } from '@/shared/bridge/library';
import { nextOf, videoOf } from '@/shared/library/episodes';
import { useText } from '@/shared/text';
import { useFirstOnes } from '@/shared/visits/useFirstOnes';
import { EpisodeRow } from './EpisodeRow';
import type { OverviewOf } from './useOverviews';
import { useSeasonName } from './useSeasonName';

/** More than a large screen shows at once. */
const FIRST = 30;

type SeasonPartProps = {
  series: Series;
  season: Season;
  /** Whether its name has to show, because nothing above it says it. */
  hasTitle: boolean;
  overviewOf: OverviewOf;
  /** The viewer marked one of its episodes by hand. */
  onMark: () => void;
};

/** The episodes of the season that is open. */
export function SeasonPart({
  series,
  season,
  hasTitle,
  overviewOf,
  onMark,
}: SeasonPartProps) {
  const { t } = useText();
  const id = useId();
  const nameOf = useSeasonName();
  const next = nextOf(series);
  const episodes = useFirstOnes(season.episodes, FIRST);

  return (
    <section aria-labelledby={id}>
      <h2 id={id} className={hasTitle ? 'mb-5 font-bold text-xl' : 'sr-only'}>
        {nameOf(season)}
      </h2>
      {season.zips > 0 ? (
        <p className="rounded-item bg-surface px-6 py-5 text-info">
          {t('series.zipped', { count: season.zips })}
        </p>
      ) : (
        <ol className="flex flex-col gap-[9px]">
          {episodes.map((episode) => (
            <EpisodeRow
              key={episode.first}
              season={season.number}
              episode={episode}
              video={videoOf(series, season.number, episode)}
              overview={overviewOf(season.number, episode.first)}
              isNext={episode === next}
              onMark={onMark}
            />
          ))}
        </ol>
      )}
    </section>
  );
}
