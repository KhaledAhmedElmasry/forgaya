import { useAccount } from '@/shared/account/AccountContext';
import { CodeList } from '@/shared/account/CodeList';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Dialog } from '@/shared/ui/Dialog';
import { Notice } from '@/shared/ui/Notice';

/** Asks before the window closes with recovery codes that nobody has saved. */
export function CloseQuestion() {
  const { t } = useText();
  const { codes, isClosing, stay, closeAnyway } = useAccount();

  if (!isClosing) {
    return null;
  }
  const buttons = (
    <>
      <Button look="second" onClick={stay}>
        {t('account.goBack')}
      </Button>
      <Button look="danger" onClick={closeAnyway}>
        {t('account.closeAnyway')}
      </Button>
    </>
  );
  return (
    <Dialog title={t('account.closeTitle')} onClose={stay}>
      <div className="mt-4 flex flex-col gap-6">
        <Notice kind="warning">
          {codes ? t('account.closeText') : t('account.closeWait')}
        </Notice>
        {codes ? (
          <CodeList codes={codes}>{buttons}</CodeList>
        ) : (
          <div className="flex gap-3">{buttons}</div>
        )}
      </div>
    </Dialog>
  );
}
