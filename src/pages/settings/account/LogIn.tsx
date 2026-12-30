import { useRef } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { LogoMark } from '@/shared/ui/LogoMark';
import { TrackItMark } from '@/shared/ui/TrackItMark';
import { StepProblem } from './StepProblem';
import { useStep } from './useStep';

/** Says what an account is for, and signs in through the browser. */
export function LogIn() {
  const { t } = useText();
  const { account, isSigning, signIn, stopSigningIn } = useAccount();
  const { isBusy, problem, run } = useStep();
  const button = useRef<HTMLButtonElement>(null);
  const hasEnded = account?.state === 'signedOut' && account.hasEnded;
  const isWaiting = isBusy || isSigning;

  return (
    <div className="grid w-full items-center gap-10 p-2 xl:grid-cols-[1fr_330px]">
      <div className="flex flex-col items-start gap-5">
        <div className="flex max-w-xl flex-col gap-2.5">
          <h3 className="font-bold text-2xl leading-tight">{t('account.heading')}</h3>
          <p className="text-text/80">
            {hasEnded ? t('account.ended') : t('account.why')}
          </p>
        </div>
        {/* Not `disabled`, because then the keyboard would lose its place. */}
        <div className="flex flex-wrap gap-3">
          <Button ref={button} aria-disabled={isWaiting} onClick={() => run(signIn)}>
            <span className="-ml-1">
              <TrackItMark size={21} look="dark" />
            </span>
            {isWaiting ? t('account.waiting') : t('account.logIn')}
          </Button>
          {isWaiting && (
            <Button
              look="second"
              onClick={() => {
                // This button goes away with its press.
                button.current?.focus();
                stopSigningIn();
              }}
            >
              {t('account.cancel')}
            </Button>
          )}
        </div>
        <p role={isWaiting ? 'status' : undefined} className="text-info text-sm">
          {isWaiting ? t('account.waitingText') : t('account.opens')}
        </p>
        <StepProblem problem={problem} />
      </div>
      <Joined />
    </div>
  );
}

/** Both apps, and what goes between them. */
function Joined() {
  return (
    <div aria-hidden="true" className="hidden items-center justify-center xl:flex">
      <div className="glass grid size-28 place-items-center rounded-[30px]">
        <LogoMark size={56} />
      </div>
      <div className="sunk h-2.5 w-14 overflow-hidden rounded-full">
        <div className="h-full bg-linear-to-r from-transparent via-main to-transparent" />
      </div>
      <div className="glass grid size-28 place-items-center rounded-[30px]">
        <TrackItMark size={54} />
      </div>
    </div>
  );
}
