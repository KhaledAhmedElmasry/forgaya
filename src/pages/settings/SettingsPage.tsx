import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { About } from './About';
import { TrackItAccount } from './account/TrackItAccount';
import { DesktopNotices } from './DesktopNotices';
import { TmdbKey } from './TmdbKey';
import { YourFolders } from './YourFolders';

const COLUMN = 'flex min-w-0 flex-col gap-[34px]';

export function SettingsPage() {
  const { t } = useText();
  const { library } = useLibrary();

  return (
    <Page title={t('settings.title')}>
      {/* Two columns in a wide window, so no card is mostly empty. They are read one by one. */}
      <div className="grid items-start gap-x-6 gap-y-[34px] xl:grid-cols-2">
        <div className={COLUMN}>
          {library !== undefined && <YourFolders folders={library?.folders ?? null} />}
          <TmdbKey />
        </div>
        <div className={COLUMN}>
          <TrackItAccount />
          <DesktopNotices />
          <About />
        </div>
      </div>
    </Page>
  );
}
