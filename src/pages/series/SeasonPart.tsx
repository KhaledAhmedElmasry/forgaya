import { useId } from 'react';
import type { Season, Series } from '@/shared/bridge/library';
import { videoOf } from '@/shared/library/episodes';
import { nextOf } from '@/shared/playing/continueList';
import { useText } from '@/shared/text';
import { useFirstOnes } from '@/shared/visits/useFirstOnes';
import { EpisodeRow } from './EpisodeRow';
import { useSeasonName } from './useSeasonName';

/** More than a large screen shows at once. */
const FIRST = 30;

type SeasonPartProps = {
  series: Series;
  season: Season;
};

/** The episodes of the season that is open. */
export function SeasonPart({ series, season }: SeasonPartProps) {
  const { t } = useText();
  const id = useId();
  const nameOf = useSeasonName();
  const next = nextOf(series);
  const episodes = useFirstOnes(season.episodes, FIRST);

  return (
    <section aria-labelledby={id}>
      {/* The pressed button above it says the same to who sees it. */}
      <h2 id={id} className="sr-only">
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
              video={videoOf(series, season.number, episode)}
              episode={episode}
              isNext={episode === next}
            />
          ))}
        </ol>
      )}
    </section>
  );
}
