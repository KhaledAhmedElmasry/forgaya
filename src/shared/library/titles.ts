import { generatePath } from 'react-router';
import type {
  Library,
  Movie,
  MovieCard,
  MovieSet,
  Series,
  Title,
  TitleKey,
} from '@/shared/bridge/library';
import { episodesOf } from './episodes';

/** The movies on the shelf, with those inside a set. */
export const moviesOf = (cards: MovieCard[]): Movie[] =>
  cards.flatMap((card) => ('set' in card ? card.set.movies : [card.movie]));

export const setsOf = (cards: MovieCard[]): MovieSet[] =>
  cards.flatMap((card) => ('set' in card ? [card.set] : []));

export const needsHelp = ({ state }: Title) => state === 'unsure' || state === 'notFound';

export const titlesToFix = ({ movies, series }: Library): Title[] =>
  [...moviesOf(movies), ...series].filter(needsHelp);

export function findTitle(
  { movies, series }: Library,
  { kind, name, year }: TitleKey,
): Movie | Series | undefined {
  const titles = kind === 'movie' ? moviesOf(movies) : series;
  return titles.find(({ key }) => key.name === name && key.year === year);
}

/** The series of the viewer with this number in TMDB. */
export const seriesWithNumber = (
  library: Library | null | undefined,
  number: number | null,
) =>
  number === null ? undefined : library?.series.find(({ tmdbId }) => tmdbId === number);

/** The title of the same kind that has a file of this one. */
export function findWithFileOf({ movies, series }: Library, title: Movie | Series) {
  const paths = new Set(pathsOf(title));
  const titles = title.key.kind === 'movie' ? moviesOf(movies) : series;
  return titles.find((other) => pathsOf(other).some((path) => paths.has(path)));
}

const pathsOf = (title: Movie | Series) =>
  ('seasons' in title ? episodesOf(title) : [title])
    .flatMap(({ versions }) => versions)
    .map(({ path }) => path);

/** The set that a movie is in, if it is in one. */
export const setWith = (cards: MovieCard[], movie: Movie) =>
  setsOf(cards).find(({ movies }) => movies.some(({ path }) => path === movie.path));

export const linkToSet = ({ id }: MovieSet) => generatePath('/movies/sets/:id', { id });

/** The address of the page about one title. */
export const linkToTitle = (key: TitleKey) =>
  addressOf(key, key.kind === 'movie' ? '/movies/title/:name?' : '/series/title/:name?');

/** The address where the viewer puts a wrong match right. */
export const linkToMatch = (key: TitleKey) =>
  addressOf(key, key.kind === 'movie' ? '/movies/match/:name?' : '/series/match/:name?');

/** A name of signs alone, as `$`, is empty. */
function addressOf({ name, year }: TitleKey, page: string) {
  const path = generatePath(page, { name });
  return year === null ? path : `${path}?year=${year}`;
}
