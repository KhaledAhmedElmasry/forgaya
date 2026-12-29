import { type ReactNode, useRef, useState } from 'react';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';

type CodeListProps = {
  codes: string[];
  /** The other buttons beside the one that copies. */
  children: ReactNode;
};

/** The recovery codes, and a way to take all of them at once. */
export function CodeList({ codes, children }: CodeListProps) {
  const { t } = useText();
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
      <ul
        ref={list}
        aria-label={t('account.codes')}
        className="grid w-full max-w-lg select-text grid-cols-2 gap-x-8 gap-y-2 rounded-item border border-line bg-raised px-6 py-4 tabular-nums wrap-anywhere"
      >
        {codes.map((code) => (
          <li key={code}>{code}</li>
        ))}
      </ul>
      <div className="flex flex-wrap items-center gap-3">
        <Button onClick={copyCodes}>{t('account.copyCodes')}</Button>
        {children}
        {copy && (
          <p role="status" className="pl-2 text-info text-sm">
            {t(`account.${copy}`)}
          </p>
        )}
      </div>
    </>
  );
}
