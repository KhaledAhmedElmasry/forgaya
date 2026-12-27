import { type SubmitEvent, useId, useRef, useState } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { TextBox } from '@/shared/ui/TextBox';
import { StepProblem } from './StepProblem';
import { useStep } from './useStep';
import { useTrackItPage } from './useTrackItPage';

/** Says what an account is for, and signs in or makes a new one. */
export function SignForm() {
  const { t } = useText();
  const { account, isSigning, signIn, signUp } = useAccount();
  const { problem, run, clearProblem } = useStep();
  const { openPage, hasNoBrowser } = useTrackItPage();
  const id = useId();
  const emailBox = useRef<HTMLInputElement>(null);
  const [isNew, setNew] = useState(false);

  // The password stays in the box alone, and is never in the state of the screens.
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    if (isSigning) {
      return;
    }
    const form = new FormData(event.currentTarget);
    const sign = isNew ? signUp : signIn;
    run(() => sign(String(form.get('email')), String(form.get('password'))));
  };

  const change = () => {
    if (!isSigning) {
      setNew(!isNew);
      clearProblem();
      emailBox.current?.focus();
    }
  };

  const hasEnded = account?.state === 'signedOut' && account.hasEnded;
  return (
    <>
      <div className="flex max-w-2xl flex-col gap-2 text-info">
        {hasEnded ? (
          <p>{t('account.ended')}</p>
        ) : (
          <>
            <p>{t('account.why')}</p>
            <p>{t('account.optional')}</p>
          </>
        )}
      </div>
      <form onSubmit={submit} className="flex w-full max-w-2xl flex-col gap-4">
        <div className="flex gap-3">
          <div className="flex-1">
            <label htmlFor={`${id}-email`} className="mb-2 block font-bold">
              {t('account.email')}
            </label>
            <TextBox
              ref={emailBox}
              id={`${id}-email`}
              name="email"
              type="email"
              autoComplete="username"
              required
            />
          </div>
          <div className="flex-1">
            <label htmlFor={`${id}-password`} className="mb-2 block font-bold">
              {t('account.password')}
            </label>
            <TextBox
              id={`${id}-password`}
              name="password"
              type="password"
              autoComplete={isNew ? 'new-password' : 'current-password'}
              aria-describedby={isNew ? `${id}-rule` : undefined}
              required
            />
            {isNew && (
              <p id={`${id}-rule`} className="mt-2 text-info text-sm">
                {t('account.passwordRule')}
              </p>
            )}
          </div>
        </div>
        {/* Not `disabled`, because then the keyboard would lose its place. */}
        <div className="flex flex-wrap gap-3">
          <Button type="submit" aria-disabled={isSigning}>
            {isNew
              ? t(isSigning ? 'account.signingUp' : 'account.signUp')
              : t(isSigning ? 'account.signingIn' : 'account.signIn')}
          </Button>
          <Button look="second" aria-disabled={isSigning} onClick={change}>
            {isNew ? t('account.toSignIn') : t('account.toSignUp')}
          </Button>
          {!isNew && (
            <Button look="second" onClick={() => openPage('forgotPassword')}>
              {t('account.forgot')}
            </Button>
          )}
        </div>
      </form>
      {hasNoBrowser && <p className="select-text">{t('account.pageFailed')}</p>}
      <StepProblem problem={problem} />
    </>
  );
}
