import type { LibraryCheck, LibraryFolders } from '@/shared/bridge/library';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Button, ButtonLink } from '@/shared/ui/Button';
import { Section } from '@/shared/ui/Section';

type YourFoldersProps = {
  folders: LibraryFolders | null;
};

export function YourFolders({ folders }: YourFoldersProps) {
  const { t } = useText();

  return (
    <Section isBeside title={t('settings.foldersTitle')}>
      <div className="flex flex-col items-start gap-5 raised rounded-card p-6">
        {folders === null ? (
          <>
            <p className="text-quiet">{t('settings.noFolders')}</p>
            <ButtonLink to="/folders">{t('folders.choose')}</ButtonLink>
          </>
        ) : (
          <ChosenFolders folders={folders} />
        )}
      </div>
    </Section>
  );
}

function ChosenFolders({ folders }: { folders: LibraryFolders }) {
  const { t } = useText();
  const { scan, scanAgain } = useLibrary();
  const isScanning = scan.state === 'running';

  return (
    <>
      <dl className="grid grid-cols-[auto_1fr] gap-x-6 gap-y-2">
        <dt className="text-quiet">{t('settings.main')}</dt>
        <dd className="wrap-anywhere">{folders.main}</dd>
        <dt className="text-quiet">{t('settings.movies')}</dt>
        <dd className="wrap-anywhere">{folders.movies}</dd>
        <dt className="text-quiet">{t('settings.series')}</dt>
        <dd className="wrap-anywhere">{folders.series}</dd>
      </dl>
      <div className="flex flex-wrap items-center gap-3">
        <Button look="second" disabled={isScanning} onClick={scanAgain}>
          {isScanning ? t('settings.scanning') : t('settings.scanAgain')}
        </Button>
        <ButtonLink look="second" to="/folders">
          {t('settings.changeFolders')}
        </ButtonLink>
        {scan.state === 'done' && <ScanResult check={scan.check} />}
      </div>
    </>
  );
}

function ScanResult({ check }: { check: LibraryCheck }) {
  const { t } = useText();
  const { added, changed, removed, milliseconds } = check;
  // The shortest time that two digits can show, so a quick scan never reads as 0.
  const seconds = Math.max(milliseconds / 1000, 0.01);

  return (
    <p role="status" className="pl-2 text-quiet text-sm">
      {added + changed + removed === 0
        ? t('settings.nothingNew', { seconds })
        : t('settings.found', { count: added, changed, removed, seconds })}
    </p>
  );
}
