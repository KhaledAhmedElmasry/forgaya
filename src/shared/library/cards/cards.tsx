import { memo } from 'react';
import type { Movie, MovieSet, Series } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { isAllWatched } from '../episodes';
import { useMissingWords } from '../missing';
import { Poster } from '../Poster';
import { linkToSet, linkToTitle, needsHelp } from '../titles';
import { Card, COVER } from './Card';

// A shelf can hold thousands of these. When the library changes, only the cards of the
// titles that changed are drawn again.

type MovieCardProps = {
  movie: Movie;
  isFromSearch?: boolean;
};

export const MovieCard = memo(({ movie, isFromSearch = false }: MovieCardProps) => (
  <Card
    to={linkToTitle(movie.key)}
    title={movie.title}
    detail={movie.year}
    isWatched={movie.watch.watched}
    asksForHelp={needsHelp(movie)}
    isFromSearch={isFromSearch}
  >
    <span className={`${COVER} aspect-2/3`}>
      <Poster file={movie.poster} icon="movies" name={movie.title} />
    </span>
  </Card>
));

type SeriesCardProps = {
  series: Series;
  isFromSearch?: boolean;
};

export const SeriesCard = memo(({ series, isFromSearch = false }: SeriesCardProps) => {
  const { t } = useText();
  const missing = useMissingWords().short(series);
  const { year } = series;
  const detail =
    year === null || missing === null
      ? (missing ?? year)
      : t('series.withMissing', { facts: year, missing });

  return (
    <Card
      to={linkToTitle(series.key)}
      title={series.title}
      detail={detail}
      isWatched={isAllWatched(series)}
      asksForHelp={needsHelp(series)}
      isFromSearch={isFromSearch}
    >
      <span className={`${COVER} aspect-2/3`}>
        <Poster file={series.poster} icon="series" name={series.title} />
      </span>
    </Card>
  );
});

type SetCardProps = {
  set: MovieSet;
  isFromSearch?: boolean;
};

/** One card for a whole set. Pressing it shows the movies in it. */
export const SetCard = memo(({ set, isFromSearch = false }: SetCardProps) => {
  const holds = useHolds()(set);

  return (
    <Card
      to={linkToSet(set)}
      title={set.name}
      detail={holds}
      isWatched={set.movies.every(({ watch }) => watch.watched)}
      asksForHelp={set.movies.some(needsHelp)}
      isFromSearch={isFromSearch}
    >
      <span className="relative block aspect-2/3">
        <span className="absolute inset-0 -top-[9px] -right-2.5 bottom-3 left-3.5 rounded-item bg-line" />
        <span className={`${COVER} absolute! inset-0`}>
          <Poster
            file={set.poster ?? set.movies[0]?.poster ?? null}
            icon="movies"
            name={set.name}
          />
        </span>
      </span>
    </Card>
  );
});

/** `2 movies, 1 part missing`. */
export function useHolds() {
  const { t } = useText();

  return ({ movies, missing }: MovieSet) =>
    missing.length === 0
      ? t('count.movies', { count: movies.length })
      : t('movies.holdsMissing', { movies: movies.length, missing: missing.length });
}
