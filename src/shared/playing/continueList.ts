import type {
  Episode,
  Library,
  Movie,
  Series,
  Title,
  Watch,
} from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { episodesOf, isTouched, nextOf } from '@/shared/library/episodes';
import { moviesOf } from '@/shared/library/titles';

/** Something the viewer started and can go on with. */
export type Started = {
  title: Movie | Series;
  video: VideoKey;
  /** `null` for a movie. */
  episode: Episode | null;
  watch: Watch;
};

/**
 * What Continue watching shows, without what the viewer took out of it. What was played
 * last comes first.
 */
export function continueList({ movies, series }: Library): Started[] {
  const started = [
    ...moviesOf(movies).filter(isThere).flatMap(startedMovie),
    ...series.filter(isThere).flatMap(startedSeries),
  ];
  return started.sort((a, b) => b.playedAt - a.playedAt).map(({ entry }) => entry);
}

const isThere = ({ isPutAway }: Title) => !isPutAway;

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
  const touched = episodesOf(series).filter(isTouched);
  const episode = nextOf(series);
  if (touched.length === 0 || episode === undefined) {
    return [];
  }
  const playedAt = Math.max(...touched.map(({ watch }) => watch.changedAt));
  const video = { title: series.key, episode: series.next };
  return [{ playedAt, entry: { title: series, video, episode, watch: episode.watch } }];
}
