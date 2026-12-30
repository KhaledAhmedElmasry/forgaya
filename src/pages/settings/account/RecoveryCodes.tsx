import { useAccount } from '@/shared/account/AccountContext';
import { CodeList } from '@/shared/account/CodeList';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';

/** Codes that were just made. TrackIt gives them once, so the viewer has to save them. */
export function RecoveryCodes({ codes }: { codes: string[] }) {
  const { t } = useText();
  const { codesAreSaved } = useAccount();

  return (
    <>
      <h3 className="font-bold">{t('account.codes')}</h3>
      <p className="max-w-2xl">{t('account.codesWhy')}</p>
      <CodeList codes={codes}>
        <Button look="second" onClick={codesAreSaved}>
          {t('account.codesSaved')}
        </Button>
      </CodeList>
    </>
  );
}
