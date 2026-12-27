import type {
  EpisodePlace,
  Library,
  MovieCard,
  Position,
  Season,
  Series,
  TitleKey,
  Watch,
} from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import type { LibraryChange } from '@/shared/library/libraryStore';

const idOf = (title: TitleKey, episode: EpisodePlace | null) =>
  JSON.stringify([
    title.kind,
    title.name,
    title.year,
    episode?.season ?? null,
    episode?.episode ?? null,
  ]);

export const isSameVideo = (one: VideoKey, other: VideoKey) =>
  idOf(one.title, one.episode) === idOf(other.title, other.episode);

/** The library while VLC plays: the video is at this place, and Continue names it. */
export function playingAt({ title, episode }: VideoKey, position: Position) {
  const changedAt = Math.floor(Date.now() / 1000);
  const follow = changeWatches([{ title, episode }], (watch) => ({
    ...watch,
    position,
    changedAt,
  }));
  if (episode === null) {
    return follow;
  }

  const id = idOf(title, null);
  return (library: Library) => {
    const followed = follow(library);
    const series = mapSame(followed.series, (one) =>
      idOf(one.key, null) === id ? { ...one, next: episode } : one,
    );
    return { ...followed, series };
  };
}

/** The library after the viewer marked these. A watched one has nowhere to go on. */
export const markedAs = (videos: VideoKey[], watched: boolean) =>
  changeWatches(videos, (watch) => ({
    ...watch,
    watched,
    position: watched ? null : watch.position,
  }));

/** Every movie, episode and series without a change stays the same object. */
function changeWatches(
  videos: VideoKey[],
  change: (watch: Watch) => Watch,
): LibraryChange {
  const wanted = new Set(videos.map(({ title, episode }) => idOf(title, episode)));
  const titles = new Set(videos.map(({ title }) => idOf(title, null)));

  const changeIn = <Video extends { watch: Watch }>(video: Video, id: string) =>
    wanted.has(id) ? { ...video, watch: change(video.watch) } : video;

  const changeCard = (card: MovieCard): MovieCard => {
    if ('movie' in card) {
      const movie = changeIn(card.movie, idOf(card.movie.key, null));
      return movie === card.movie ? card : { movie };
    }
    const movies = mapSame(card.set.movies, (one) => changeIn(one, idOf(one.key, null)));
    return movies === card.set.movies ? card : { set: { ...card.set, movies } };
  };

  const changeSeries = (series: Series): Series => {
    if (!titles.has(idOf(series.key, null))) {
      return series;
    }
    const seasons = mapSame(series.seasons, (season: Season) => {
      const episodes = mapSame(season.episodes, (one) =>
        changeIn(one, idOf(series.key, { season: season.number, episode: one.first })),
      );
      return episodes === season.episodes ? season : { ...season, episodes };
    });
    return seasons === series.seasons ? series : { ...series, seasons };
  };

  return (library) => ({
    ...library,
    movies: mapSame(library.movies, changeCard),
    series: mapSame(library.series, changeSeries),
  });
}

/** As `map`, but gives the same list back when nothing in it changed. */
function mapSame<Item>(items: Item[], change: (item: Item) => Item): Item[] {
  const changed = items.map(change);
  return changed.some((item, index) => item !== items[index]) ? changed : items;
}
