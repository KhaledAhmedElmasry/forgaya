import { type SubmitEvent, useId } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { TextBox } from '@/shared/ui/TextBox';
import { StepProblem } from './StepProblem';
import { useStep } from './useStep';

/** Makes new recovery codes, for who has lost theirs. They show in place of this. */
export function NewCodes({ onCancel }: { onCancel: () => void }) {
  const { t } = useText();
  const { newCodes } = useAccount();
  const { isBusy, problem, run } = useStep();
  const id = useId();

  // The password stays in the box alone, and is never in the state of the screens.
  const submit = (event: SubmitEvent<HTMLFormElement>) => {
    event.preventDefault();
    const form = new FormData(event.currentTarget);
    run(() => newCodes(String(form.get('password'))));
  };

  return (
    <form onSubmit={submit} className="flex w-full max-w-2xl flex-col gap-4">
      <Notice kind="warning">{t('account.newCodesText')}</Notice>
      <div className="max-w-xs">
        <label htmlFor={id} className="mb-2 block font-bold">
          {t('account.yourPassword')}
        </label>
        <TextBox
          id={id}
          name="password"
          type="password"
          autoComplete="current-password"
          required
        />
      </div>
      <div className="flex gap-3">
        <Button type="submit" aria-disabled={isBusy}>
          {isBusy ? t('account.generating') : t('account.generate')}
        </Button>
        <Button
          look="second"
          aria-disabled={isBusy}
          onClick={() => {
            if (!isBusy) {
              onCancel();
            }
          }}
        >
          {t('account.cancel')}
        </Button>
      </div>
      <StepProblem problem={problem} />
    </form>
  );
}
