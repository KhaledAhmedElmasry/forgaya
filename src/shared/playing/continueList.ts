import type { Episode, Library, Movie, Series, Watch } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { moviesOf } from '@/shared/library/titles';

/** Something the viewer started and can go on with. */
export type Started = {
  title: Movie | Series;
  video: VideoKey;
  /** `null` for a movie. */
  episode: Episode | null;
  watch: Watch;
};

/** What Continue watching shows. What was played last comes first. */
export function continueList({ movies, series }: Library): Started[] {
  const started = [
    ...moviesOf(movies).flatMap(startedMovie),
    ...series.flatMap(startedSeries),
  ];
  return started.sort((a, b) => b.playedAt - a.playedAt).map(({ entry }) => entry);
}

type Dated = { playedAt: number; entry: Started };

function startedMovie(movie: Movie): Dated[] {
  const { key, watch } = movie;
  if (watch.position === null) {
    return [];
  }
  const video = { title: key, episode: null };
  return [
    { playedAt: watch.changedAt, entry: { title: movie, video, episode: null, watch } },
  ];
}

/** A series goes on with its next episode, even when that one was not started. */
function startedSeries(series: Series): Dated[] {
  const episodes = series.seasons.flatMap((season) => season.episodes);
  const playedAt = Math.max(0, ...episodes.map(({ watch }) => watch.changedAt));
  const episode = nextOf(series);
  if (playedAt === 0 || episode === undefined) {
    return [];
  }
  const video = { title: series.key, episode: series.next };
  return [{ playedAt, entry: { title: series, video, episode, watch: episode.watch } }];
}

/** The episode that Continue plays. */
export function nextOf({ next, seasons }: Series): Episode | undefined {
  return seasons
    .find(({ number }) => number === next?.season)
    ?.episodes.find(({ first }) => first === next?.episode);
}
