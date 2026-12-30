import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { About } from './About';
import { TrackItAccount } from './account/TrackItAccount';
import { DesktopNotices } from './DesktopNotices';
import { TmdbKey } from './TmdbKey';
import { YourFolders } from './YourFolders';

export function SettingsPage() {
  const { t } = useText();
  const { library } = useLibrary();

  return (
    <Page title={t('settings.title')}>
      {library !== undefined && <YourFolders folders={library?.folders ?? null} />}
      <TmdbKey />
      <TrackItAccount />
      <DesktopNotices />
      <About />
    </Page>
  );
}
