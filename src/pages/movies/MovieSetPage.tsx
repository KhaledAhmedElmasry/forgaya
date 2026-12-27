import { Link, Navigate, useParams } from 'react-router';
import { useLibrary } from '@/shared/library/LibraryContext';
import { moviesOfSet } from '@/shared/library/movieSets';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { MovieCard, MovieGrid } from './MovieGrid';

/** The movies of one set. */
export function MovieSetPage() {
  const { t } = useText();
  const { name = '' } = useParams();
  const { library } = useLibrary();

  if (library === undefined) {
    return null;
  }

  // The set can be gone after a scan, such as when its folder was renamed.
  const movies = moviesOfSet(library?.movies ?? [], name);
  if (movies.length === 0) {
    return <Navigate to="/movies" replace />;
  }

  return (
    <Page title={name}>
      <p className="-mt-4">
        <Link
          to="/movies"
          draggable={false}
          className="font-bold text-main hover:text-text"
        >
          {t('movies.all')}
        </Link>
      </p>
      <MovieGrid>
        {movies.map((movie) => (
          <MovieCard key={movie.path} movie={movie} />
        ))}
      </MovieGrid>
    </Page>
  );
}
