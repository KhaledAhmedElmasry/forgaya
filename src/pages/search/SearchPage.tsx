import { useText } from '@/shared/text';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Page } from '@/shared/ui/Page';

export function SearchPage() {
  const { t } = useText();

  return (
    <Page title={t('search.title')}>
      <EmptyState
        icon="search"
        title={t('search.emptyTitle')}
        text={t('search.emptyText')}
      />
    </Page>
  );
}
