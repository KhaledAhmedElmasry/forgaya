import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { About } from './About';
import { FilesToFix } from './FilesToFix';
import { YourFolders } from './YourFolders';

export function SettingsPage() {
  const { t } = useText();
  const { library } = useLibrary();

  return (
    <Page title={t('settings.title')}>
      {library !== undefined && <YourFolders folders={library?.folders ?? null} />}
      {library && <FilesToFix unclear={library.unclear} />}
      <About />
    </Page>
  );
}
