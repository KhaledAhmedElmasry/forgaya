import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useLibrary } from '@/shared/library/LibraryContext';
import { toCards } from '@/shared/library/movieSets';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { MovieCard, MovieGrid, SetCard } from './MovieGrid';

export function MoviesPage() {
  const { t } = useText();
  const { library } = useLibrary();

  return (
    <Page title={t('movies.title')}>
      {library?.movies.length ? (
        <MovieGrid>
          {toCards(library.movies).map((card) =>
            'set' in card ? (
              <SetCard key={`set ${card.set.name}`} set={card.set} />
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
