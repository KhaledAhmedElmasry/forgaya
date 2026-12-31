import { useMemo } from 'react';
import type { Series } from '@/shared/bridge/library';
import { SeriesCard } from '@/shared/library/cards/cards';
import { EmptyShelf } from '@/shared/library/EmptyShelf';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { OnTop } from '@/shared/library/shelf/OnTop';
import { seriesOnShelf } from '@/shared/library/shelf/shelfOrder';
import { TitleShelf } from '@/shared/library/shelf/TitleShelf';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { PlaySeries } from './PlaySeries';
import { useSeriesFacts } from './useSeriesFacts';

export function SeriesPage() {
  const { t } = useText();
  const library = useSavedLibrary();

  if (library?.series.length) {
    return <AllSeries series={library.series} />;
  }
  return (
    <Page title={t('series.title')}>
      {library !== undefined && (
        <EmptyShelf title={t('series.emptyTitle')} text={t('series.emptyText')} />
      )}
    </Page>
  );
}

function AllSeries({ series }: { series: Series[] }) {
  const { t } = useText();
  const factsOf = useSeriesFacts();
  const shelf = useMemo(() => seriesOnShelf(series), [series]);

  return (
    <div className="flex min-h-full flex-col gap-[30px]">
      <OnTop
        titles={series}
        factsOf={(one) => factsOf(one)}
        playOf={(one) => <PlaySeries series={one} />}
      />
      <TitleShelf title={t('series.title')} shelf={shelf}>
        {(one) => <SeriesCard series={one} />}
      </TitleShelf>
    </div>
  );
}
