import { useAccount } from '@/shared/account/AccountContext';
import { CodeList } from '@/shared/account/CodeList';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { ConfirmEmail } from './ConfirmEmail';

/** Codes that were just made. TrackIt gives them once, so the viewer has to save them. */
export function RecoveryCodes({ codes }: { codes: string[] }) {
  const { t } = useText();
  const { account, codesAreSaved } = useAccount();
  // Another account was used here before, so this one is new.
  const isNew =
    account?.state === 'joining' ||
    (account?.state === 'signedIn' && !account.isVerified);

  return (
    <>
      <h3 className="font-bold">{t('account.codes')}</h3>
      <p className="max-w-2xl">{t('account.codesWhy')}</p>
      <CodeList codes={codes}>
        <Button look="second" onClick={codesAreSaved}>
          {t('account.codesSaved')}
        </Button>
      </CodeList>
      {isNew && <ConfirmEmail email={account.email} />}
    </>
  );
}
