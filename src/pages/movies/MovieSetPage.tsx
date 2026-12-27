import { Navigate, useParams } from 'react-router';
import type { MissingPart, Movie, MovieSet } from '@/shared/bridge/library';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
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

  if (library === undefined) {
    return null;
  }

  // The set can be gone after a scan, such as when its folder was renamed.
  const set = library?.movies
    .map((card) => ('set' in card ? card.set : null))
    .find((set) => set?.id === id);
  if (!set) {
    return <Navigate to="/movies" replace />;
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

/** Oldest first. Those without a year come last. */
function inOrder({ movies, missing }: MovieSet): (Movie | MissingPart)[] {
  return [...movies, ...missing].sort(
    (a, b) => (a.year ?? Number.MAX_VALUE) - (b.year ?? Number.MAX_VALUE),
  );
}
