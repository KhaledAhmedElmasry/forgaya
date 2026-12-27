import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { MovieCard, MovieGrid, SetCard } from './MovieGrid';

export function MoviesPage() {
  const { t } = useText();
  const library = useSavedLibrary();

  return (
    <Page title={t('movies.title')}>
      {library?.movies.length ? (
        <MovieGrid>
          {library.movies.map((card) =>
            'set' in card ? (
              <SetCard key={card.set.id} set={card.set} />
            ) : (
              <MovieCard key={card.movie.path} movie={card.movie} />
            ),
          )}
        </MovieGrid>
      ) : (
        library !== undefined && (
          <EmptyShelf
            icon="movies"
            title={t('movies.emptyTitle')}
            text={t('movies.emptyText')}
          />
        )
      )}
    </Page>
  );
}
