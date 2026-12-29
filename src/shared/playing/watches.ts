import type {
  EpisodePlace,
  Library,
  Movie,
  MovieCard,
  Position,
  Season,
  Series,
  Title,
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
  const show = changeTitle(title, (one) => ({
    ...one,
    isPutAway: false,
    ...('next' in one ? { next: episode } : {}),
  }));
  return (library: Library) => show(follow(library));
}

/** The library after the viewer took a title out of Continue watching. */
export const putAwayFrom = (title: TitleKey) =>
  changeTitle(title, (one) => ({ ...one, isPutAway: true }));

function changeTitle(
  title: TitleKey,
  change: <One extends Title>(one: One) => One,
): LibraryChange {
  const id = idOf(title, null);
  const changeOne = <One extends Title>(one: One) =>
    idOf(one.key, null) === id ? change(one) : one;

  return (library) => ({
    ...library,
    movies: mapMovies(library.movies, changeOne),
    series: mapSame(library.series, changeOne),
  });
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
    movies: mapMovies(library.movies, (one) => changeIn(one, idOf(one.key, null))),
    series: mapSame(library.series, changeSeries),
  });
}

/** Changes the movies on the shelf, also those inside a set. */
const mapMovies = (cards: MovieCard[], change: (movie: Movie) => Movie) =>
  mapSame(cards, (card): MovieCard => {
    if ('movie' in card) {
      const movie = change(card.movie);
      return movie === card.movie ? card : { movie };
    }
    const movies = mapSame(card.set.movies, change);
    return movies === card.set.movies ? card : { set: { ...card.set, movies } };
  });

/** As `map`, but gives the same list back when nothing in it changed. */
function mapSame<Item>(items: Item[], change: (item: Item) => Item): Item[] {
  const changed = items.map(change);
  return changed.some((item, index) => item !== items[index]) ? changed : items;
}
