import { useId, useRef, useState } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { ConfirmEmail } from './ConfirmEmail';

/** The codes of a new account. TrackIt gives them once, so the viewer has to save them. */
export function RecoveryCodes({ codes }: { codes: string[] }) {
  const { t } = useText();
  const { account, codesAreSaved } = useAccount();
  const id = useId();
  const list = useRef<HTMLUListElement>(null);
  const [copy, setCopy] = useState<'copied' | 'selected' | null>(null);

  const copyCodes = async () => {
    try {
      await navigator.clipboard.writeText(codes.join('\n'));
      setCopy('copied');
    } catch {
      if (list.current) {
        window.getSelection()?.selectAllChildren(list.current);
      }
      setCopy('selected');
    }
  };

  return (
    <>
      <h3 id={id} className="font-bold">
        {t('account.codes')}
      </h3>
      <p className="max-w-2xl">{t('account.codesWhy')}</p>
      <ul
        ref={list}
        aria-labelledby={id}
        className="grid w-full max-w-lg select-text grid-cols-2 gap-x-8 gap-y-2 rounded-item border border-line bg-raised px-6 py-4 tabular-nums wrap-anywhere"
      >
        {codes.map((code) => (
          <li key={code}>{code}</li>
        ))}
      </ul>
      <div className="flex flex-wrap items-center gap-3">
        <Button onClick={copyCodes}>{t('account.copyCodes')}</Button>
        <Button look="second" onClick={codesAreSaved}>
          {t('account.codesSaved')}
        </Button>
        {copy && (
          <p role="status" className="pl-2 text-info text-sm">
            {t(`account.${copy}`)}
          </p>
        )}
      </div>
      {account && account.state !== 'signedOut' && <ConfirmEmail email={account.email} />}
    </>
  );
}
