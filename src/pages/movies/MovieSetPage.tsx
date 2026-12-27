import { useState } from 'react';
import { Navigate, useParams } from 'react-router';
import type { MissingPart, Movie, MovieSet } from '@/shared/bridge/library';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { linkToSet, setsOf } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { BackLink } from '@/shared/ui/BackLink';
import { Page } from '@/shared/ui/Page';
import { MissingCard, MovieCard, MovieGrid, useHolds } from './MovieGrid';

/** The movies of one set, and between them the parts that are missing. */
export function MovieSetPage() {
  const { t } = useText();
  const { id } = useParams();
  const library = useSavedLibrary();
  const holds = useHolds();
  const [shown, setShown] = useState<MovieSet | null>(null);

  if (library === undefined) {
    return null;
  }

  const sets = setsOf(library?.movies ?? []);
  const set = sets.find((set) => set.id === id);
  if (!set) {
    // A set of a folder becomes one of TMDB once it is known. After a scan it can
    // also be gone, such as when its movies were moved.
    const next = shown && sets.find((set) => haveSameMovie(set, shown));
    return <Navigate to={next ? linkToSet(next) : '/movies'} replace />;
  }
  if (set !== shown) {
    setShown(set);
  }

  return (
    <Page title={set.name}>
      <BackLink to="/movies">{t('movies.all')}</BackLink>
      <p className="-mt-3 text-info">{holds(set)}</p>
      <MovieGrid>
        {inOrder(set).map((part) =>
          'path' in part ? (
            <MovieCard key={part.path} movie={part} />
          ) : (
            <MissingCard key={`${part.title} ${part.year} ${part.poster}`} part={part} />
          ),
        )}
      </MovieGrid>
    </Page>
  );
}

const haveSameMovie = (a: MovieSet, b: MovieSet) =>
  a.movies.some(({ path }) => b.movies.some((movie) => movie.path === path));

/** Oldest first. Those without a year come last. */
function inOrder({ movies, missing }: MovieSet): (Movie | MissingPart)[] {
  return [...movies, ...missing].sort(
    (a, b) => (a.year ?? Number.MAX_VALUE) - (b.year ?? Number.MAX_VALUE),
  );
}
