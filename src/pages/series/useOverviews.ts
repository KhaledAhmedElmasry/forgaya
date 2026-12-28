import { useEffect, useState } from 'react';
import { loadOverviews, type Series } from '@/shared/bridge/library';

/** Gives what happens in an episode, or `undefined` if that is not known. */
export type OverviewOf = (season: number, episode: number) => string | undefined;

const idOf = (season: number, episode: number) => `${season} ${episode}`;

/**
 * What happens in the episodes of a series. The page shows before it comes, and asks again
 * when the series changes, because names can still be found then.
 */
export function useOverviews(series: Series): OverviewOf {
  const [overviews, setOverviews] = useState<ReadonlyMap<string, string>>(new Map());

  useEffect(() => {
    let isWanted = true;
    loadOverviews(series.key).then(
      (found) => {
        if (isWanted) {
          setOverviews(
            new Map(
              found.map(({ season, episode, overview }) => [
                idOf(season, episode),
                overview,
              ]),
            ),
          );
        }
      },
      // Saved data that can not be read is a problem that every page shows already.
      () => {},
    );
    return () => {
      isWanted = false;
    };
  }, [series]);

  return (season, episode) => overviews.get(idOf(season, episode));
}
