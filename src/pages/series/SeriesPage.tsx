import { useText } from '@/shared/text';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Page } from '@/shared/ui/Page';

export function SeriesPage() {
  const { t } = useText();

  return (
    <Page title={t('series.title')}>
      <EmptyState
        icon="series"
        title={t('series.emptyTitle')}
        text={t('series.emptyText')}
      />
    </Page>
  );
}
