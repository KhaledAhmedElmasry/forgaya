import { useLayoutEffect, useRef } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { useLibrary } from '@/shared/library/LibraryContext';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { Section } from '@/shared/ui/Section';
import { JoinQuestion } from './JoinQuestion';
import { RecoveryCodes } from './RecoveryCodes';
import { SignedIn } from './SignedIn';
import { SignForm } from './SignForm';

/** The account on TrackIt, if the viewer wants one. */
export function TrackItAccount() {
  const { t } = useText();
  const { account, problem, codes, isSigning } = useAccount();
  const { hasKey } = useLibrary();
  const step = codes ? 'codes' : isSigning ? 'signedOut' : account?.state;
  const { card, goOn, ...follow } = useKeyboardIn(step);

  return (
    <Section title={t('account.title')}>
      <div
        ref={card}
        tabIndex={-1}
        {...follow}
        className="flex flex-col items-start gap-5 rounded-card bg-surface px-6 py-5"
      >
        {step === undefined && problem && <NoAnswer />}
        {step === 'signedOut' && <SignForm />}
        {codes && <RecoveryCodes codes={codes} />}
        {step === 'joining' && account?.state === 'joining' && (
          <JoinQuestion email={account.email} before={account.before} />
        )}
        {step === 'signedIn' && account?.state === 'signedIn' && (
          <SignedIn account={account} onStep={goOn} />
        )}
        {(step === 'signedOut' || step === 'signedIn') && hasKey === false && (
          <p className="max-w-2xl text-info">{t('account.needsNames')}</p>
        )}
      </div>
    </Section>
  );
}

/**
 * Each step takes away what was pressed. If the keyboard was in the card, it goes on from
 * there. If it was elsewhere, it stays, because a step can also come from TrackIt.
 */
function useKeyboardIn(step: string | undefined) {
  const card = useRef<HTMLDivElement>(null);
  const wasInside = useRef(false);
  const lastStep = useRef(step);

  // What leaves the page with the focus does not tell React, so `wasInside` stays true.
  useLayoutEffect(() => {
    if (lastStep.current !== step) {
      lastStep.current = step;
      if (wasInside.current && document.activeElement === document.body) {
        card.current?.focus();
      }
    }
  }, [step]);

  return {
    card,
    goOn: () => card.current?.focus(),
    onFocus: () => {
      wasInside.current = true;
    },
    onBlur: () => {
      wasInside.current = false;
    },
  };
}

/** Rust could not say which account there is. */
function NoAnswer() {
  const { t } = useText();
  const { problem, askAgain } = useAccount();
  const words = useProblemWords();

  return (
    <>
      {problem && (
        <div className="max-w-2xl">
          <Notice kind="problem">{words(problem)}</Notice>
        </div>
      )}
      <Button onClick={askAgain}>{t('account.tryAgain')}</Button>
    </>
  );
}
