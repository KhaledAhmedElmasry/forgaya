import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { About } from './About';
import { TrackItAccount } from './account/TrackItAccount';
import { DesktopNotices } from './DesktopNotices';
import { TmdbKey } from './TmdbKey';
import { YourFolders } from './YourFolders';

/** All of it is one block, in the middle of a window that is wider than the block reads well. */
export function SettingsPage() {
  const { t } = useText();
  const { library } = useLibrary();

  return (
    <div className="mx-auto w-full max-w-[1240px]">
      <Page title={t('settings.title')}>
        <div className="raised rounded-card [--button-height:42px]">
          {library !== undefined && <YourFolders folders={library?.folders ?? null} />}
          <TmdbKey />
          <TrackItAccount />
          <DesktopNotices />
          <About />
        </div>
      </Page>
    </div>
  );
}
