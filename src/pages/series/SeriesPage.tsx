import { CardGrid } from '@/shared/library/cards/CardGrid';
import { SeriesCard } from '@/shared/library/cards/cards';
import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { linkToTitle } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';

export function SeriesPage() {
  const { t } = useText();
  const library = useSavedLibrary();

  return (
    <Page title={t('series.title')}>
      {library?.series.length ? (
        <CardGrid>
          {library.series.map((series) => (
            <li key={linkToTitle(series.key)}>
              <SeriesCard series={series} />
            </li>
          ))}
        </CardGrid>
      ) : (
        library !== undefined && (
          <EmptyShelf
            icon="series"
            title={t('series.emptyTitle')}
            text={t('series.emptyText')}
          />
        )
      )}
    </Page>
  );
}
