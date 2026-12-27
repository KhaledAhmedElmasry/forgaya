import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { SeriesRow } from './SeriesRow';

export function SeriesPage() {
  const { t } = useText();
  const library = useSavedLibrary();

  return (
    <Page title={t('series.title')}>
      {library?.series.length ? (
        <ul className="flex flex-col gap-3">
          {library.series.map((series) => (
            <SeriesRow key={`${series.key.name} ${series.key.year}`} series={series} />
          ))}
        </ul>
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
