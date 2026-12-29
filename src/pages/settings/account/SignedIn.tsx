import { useState } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import type { Account } from '@/shared/bridge/account';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { ConfirmEmail } from './ConfirmEmail';
import { NewCodes } from './NewCodes';
import { StepProblem } from './StepProblem';
import { SyncLine } from './SyncLine';
import { useStep } from './useStep';
import { useTrackItPage } from './useTrackItPage';

type SignedInProps = {
  account: Extract<Account, { state: 'signedIn' }>;
  /** What was pressed is about to go away. */
  onStep: () => void;
};

/** Whose account this is, and how far the syncing is. */
export function SignedIn({ account, onStep }: SignedInProps) {
  const { t } = useText();
  const { syncNow } = useAccount();
  const { isBusy, problem, run } = useStep();
  const { openPage, hasNoBrowser } = useTrackItPage();
  const [open, setOpen] = useState<'leaving' | 'newCodes' | null>(null);
  const [isAsked, setAsked] = useState(false);
  const { email, isVerified, sync } = account;
  const isSyncing = isBusy || sync.state === 'running';
  const show = (next: typeof open) => {
    setOpen(next);
    onStep();
  };

  if (open === 'leaving') {
    return <SignOutQuestion onStay={() => show(null)} />;
  }
  if (open === 'newCodes') {
    return <NewCodes onCancel={() => show(null)} />;
  }
  return (
    <>
      <p className="wrap-anywhere">
        <span className="text-info">{t('account.signedInAs')}</span>{' '}
        <span className="select-text font-bold">{email}</span>
      </p>
      {!isVerified && <ConfirmEmail email={email} />}
      <SyncLine sync={sync} isAsked={isAsked} />
      <div className="flex flex-wrap gap-3">
        <Button
          look="second"
          aria-disabled={isSyncing}
          // The syncs that come later are not the ones that were asked for.
          onBlur={() => setAsked(false)}
          onClick={() => {
            if (!isSyncing) {
              setAsked(true);
              run(syncNow);
            }
          }}
        >
          {t('account.syncNow')}
        </Button>
        <Button look="second" onClick={() => openPage('home')}>
          {t('account.open')}
        </Button>
        <Button look="second" onClick={() => show('newCodes')}>
          {t('account.newCodes')}
        </Button>
        <Button look="second" onClick={() => show('leaving')}>
          {t('account.signOut')}
        </Button>
      </div>
      {hasNoBrowser && <p className="select-text">{t('account.pageFailed')}</p>}
      <StepProblem problem={problem} />
    </>
  );
}

function SignOutQuestion({ onStay }: { onStay: () => void }) {
  const { t } = useText();
  const { signOut } = useAccount();
  const { isBusy, problem, run } = useStep();

  return (
    <>
      <p className="max-w-2xl">{t('account.signOutText')}</p>
      <div className="flex gap-3">
        <Button onClick={onStay}>{t('account.staySignedIn')}</Button>
        <Button look="second" aria-disabled={isBusy} onClick={() => run(signOut)}>
          {t('account.signOut')}
        </Button>
      </div>
      <StepProblem problem={problem} />
    </>
  );
}
