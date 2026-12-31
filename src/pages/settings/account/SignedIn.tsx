import { useState } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { type Account, openTrackIt } from '@/shared/bridge/account';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { TextButton } from '@/shared/ui/TextButton';
import { TrackItMark } from '@/shared/ui/TrackItMark';
import { ConfirmEmail } from './ConfirmEmail';
import { NewCodes } from './NewCodes';
import { StepProblem } from './StepProblem';
import { SyncLine } from './SyncLine';
import { useStep } from './useStep';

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
  const [hasNoBrowser, setNoBrowser] = useState(false);
  const [open, setOpen] = useState<'leaving' | 'newCodes' | null>(null);
  const [isAsked, setAsked] = useState(false);
  const { email, isVerified, sync } = account;
  const openWebsite = async () => {
    setNoBrowser(!(await openTrackIt().catch(() => false)));
  };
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
      <div className="flex w-full items-center gap-5">
        <div className="grid size-14 shrink-0 place-items-center rounded-item sunk">
          <TrackItMark size={27} />
        </div>
        <div className="flex min-w-0 flex-1 flex-col gap-0.5">
          <p className="wrap-anywhere">
            <span className="sr-only">{t('account.signedInAs')} </span>
            <span className="select-text font-bold">{email}</span>
          </p>
          <SyncLine sync={sync} isAsked={isAsked} />
        </div>
      </div>
      {!isVerified && <ConfirmEmail email={email} />}
      <div className="flex flex-wrap items-center gap-x-6 gap-y-4">
        <div className="flex gap-3">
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
          <Button look="second" onClick={() => show('leaving')}>
            {t('account.signOut')}
          </Button>
        </div>
        <div className="flex flex-wrap gap-6">
          <TextButton onClick={() => openWebsite()}>{t('account.open')}</TextButton>
          <TextButton onClick={() => show('newCodes')}>
            {t('account.newCodes')}
          </TextButton>
        </div>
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
