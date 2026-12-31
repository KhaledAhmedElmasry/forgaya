import { useEffect, useRef, useState } from 'react';
import type {
  Episode,
  EpisodePlace,
  MissingEpisode,
  Season,
  Series,
} from '@/shared/bridge/library';
import { episodeAt, videoOf } from '@/shared/library/episodes';
import { missingIn } from '@/shared/library/missing';
import { useText } from '@/shared/text';
import { useFirstOnes } from '@/shared/visits/useFirstOnes';
import { EpisodeRow } from './EpisodeRow';
import { MissingRow } from './MissingRow';
import type { OverviewOf } from './useOverviews';
import { useSeasonName } from './useSeasonName';

/** More than a large screen shows at once. */
const FIRST = 30;

type SeasonPartProps = {
  series: Series;
  season: Season;
  overviewOf: OverviewOf;
  /** The viewer marked one of its episodes by hand. */
  onMark: () => void;
};

/** The episodes of the season that is open. */
export function SeasonPart({ series, season, overviewOf, onMark }: SeasonPartProps) {
  const { t } = useText();
  const nameOf = useSeasonName();
  const { list, place, hold } = useSteadyPlace(series.next);
  const next = episodeAt(series, place);
  const missing = missingIn(series, season.number);
  const episodes = useFirstOnes(inOrder(season.episodes, missing?.episodes ?? []), FIRST);

  return (
    <section aria-label={nameOf(season)}>
      {missing?.isWhole && <p className="mb-[18px]">{t('series.missingSeason')}</p>}
      {season.zips > 0 ? (
        <p className="sunk rounded-item px-6 py-5 text-quiet">
          {t('series.zipped', { count: season.zips })}
        </p>
      ) : (
        <ol ref={list} className="raised flex flex-col gap-0.5 rounded-card p-2">
          {episodes.map((episode) =>
            'first' in episode ? (
              <EpisodeRow
                key={episode.first}
                season={season.number}
                episode={episode}
                video={videoOf(series, season.number, episode)}
                overview={overviewOf(season.number, episode.first)}
                isNext={episode === next}
                onMark={() => {
                  hold();
                  onMark();
                }}
              />
            ) : (
              <MissingRow key={`missing ${episode.number}`} episode={episode} />
            ),
          )}
        </ol>
      )}
    </section>
  );
}

/**
 * The episode to go on with has a higher row, so another one moves the rows between them.
 * After a mark by hand it waits until the mouse leaves the list. If not, a second press at
 * the same spot would miss the circle, and play the episode.
 */
function useSteadyPlace(next: EpisodePlace | null) {
  const list = useRef<HTMLOListElement>(null);
  const isOver = useRef(false);
  const [held, setHeld] = useState<{ place: EpisodePlace | null } | null>(null);
  const place = held === null ? next : held.place;

  // The tick can go away under the mouse, and then the list never hears that the mouse left.
  // So this looks at where the mouse is.
  useEffect(() => {
    const look = ({ target }: Event) => {
      isOver.current = target instanceof Node && !!list.current?.contains(target);
      if (!isOver.current) {
        setHeld(null);
      }
    };
    document.addEventListener('pointermove', look);
    return () => document.removeEventListener('pointermove', look);
  }, []);

  return {
    list,
    place,
    hold: () => {
      if (isOver.current) {
        setHeld({ place });
      }
    },
  };
}

/** Puts the episodes that are missing between the others. */
const inOrder = (
  episodes: Episode[],
  missing: MissingEpisode[],
): (Episode | MissingEpisode)[] =>
  missing.length === 0
    ? episodes
    : [...episodes, ...missing].sort((a, b) => placeOf(a) - placeOf(b));

const placeOf = (episode: Episode | MissingEpisode) =>
  'first' in episode ? episode.first : episode.number;
