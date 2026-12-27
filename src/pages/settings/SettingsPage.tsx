import { useText } from '@/shared/text';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Page } from '@/shared/ui/Page';
import { About } from './About';

export function SettingsPage() {
  const { t } = useText();

  return (
    <Page title={t('settings.title')}>
      <EmptyState
        icon="settings"
        title={t('settings.emptyTitle')}
        text={t('settings.emptyText')}
      />
      <About />
    </Page>
  );
}
