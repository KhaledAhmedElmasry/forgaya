import { CardGrid } from '@/shared/library/cards/CardGrid';
import { MovieCard, SetCard } from '@/shared/library/cards/cards';
import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';

export function MoviesPage() {
  const { t } = useText();
  const library = useSavedLibrary();

  return (
    <Page title={t('movies.title')}>
      {library?.movies.length ? (
        <CardGrid>
          {library.movies.map((card) =>
            'set' in card ? (
              <li key={card.set.id}>
                <SetCard set={card.set} />
              </li>
            ) : (
              <li key={card.movie.path}>
                <MovieCard movie={card.movie} />
              </li>
            ),
          )}
        </CardGrid>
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
