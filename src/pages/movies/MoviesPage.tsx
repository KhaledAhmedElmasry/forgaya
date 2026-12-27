import { useText } from '@/shared/text';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Page } from '@/shared/ui/Page';

export function MoviesPage() {
  const { t } = useText();

  return (
    <Page title={t('movies.title')}>
      <EmptyState
        icon="movies"
        title={t('movies.emptyTitle')}
        text={t('movies.emptyText')}
      />
    </Page>
  );
}
