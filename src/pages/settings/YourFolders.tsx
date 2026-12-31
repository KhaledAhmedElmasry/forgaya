import type { LibraryCheck, LibraryFolders } from '@/shared/bridge/library';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';
import { Button, ButtonLink } from '@/shared/ui/Button';
import { Part, Row } from './Part';

type YourFoldersProps = {
  folders: LibraryFolders | null;
};

export function YourFolders({ folders }: YourFoldersProps) {
  const { t } = useText();

  return (
    <Part title={t('settings.foldersTitle')}>
      {folders === null ? (
        <Row action={<ButtonLink to="/folders">{t('folders.choose')}</ButtonLink>}>
          <p className="text-quiet">{t('settings.noFolders')}</p>
        </Row>
      ) : (
        <ChosenFolders folders={folders} />
      )}
    </Part>
  );
}

function ChosenFolders({ folders }: { folders: LibraryFolders }) {
  const { t } = useText();
  const { scan, scanAgain } = useLibrary();
  const isScanning = scan.state === 'running';

  return (
    <>
      <Row
        name={t('settings.main')}
        action={
          <ButtonLink look="second" to="/folders">
            {t('settings.changeFolders')}
          </ButtonLink>
        }
      >
        <p className="select-text wrap-anywhere">{folders.main}</p>
        <p className="text-quiet text-sm wrap-anywhere">{t('settings.inIt', folders)}</p>
      </Row>
      <Row
        name={t('settings.newFiles')}
        action={
          <Button look="second" disabled={isScanning} onClick={scanAgain}>
            {isScanning ? t('settings.scanning') : t('settings.scanAgain')}
          </Button>
        }
      >
        {scan.state === 'done' ? (
          <ScanResult check={scan.check} />
        ) : (
          <p className="text-quiet text-sm">{t('settings.newFilesText')}</p>
        )}
      </Row>
    </>
  );
}

function ScanResult({ check }: { check: LibraryCheck }) {
  const { t } = useText();
  const { added, changed, removed, milliseconds } = check;
  // The shortest time that two digits can show, so a quick scan never reads as 0.
  const seconds = Math.max(milliseconds / 1000, 0.01);

  return (
    <p role="status" className="text-quiet text-sm">
      {added + changed + removed === 0
        ? t('settings.nothingNew', { seconds })
        : t('settings.found', { count: added, changed, removed, seconds })}
    </p>
  );
}
