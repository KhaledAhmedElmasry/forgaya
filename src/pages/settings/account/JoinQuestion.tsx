import { useId } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { StepProblem } from './StepProblem';
import { useStep } from './useStep';

type JoinQuestionProps = {
  email: string;
  /** The address of the account that was used here before. */
  before: string;
};

/** Asks what to do with the progress on this computer, which may be of someone else. */
export function JoinQuestion({ email, before }: JoinQuestionProps) {
  const { t } = useText();
  const { answerJoining, signOut } = useAccount();
  const { isBusy, problem, run } = useStep();
  const id = useId();

  return (
    <>
      <p className="max-w-2xl wrap-anywhere">{t('account.joining', { email, before })}</p>
      <div className="flex flex-col items-start gap-2">
        <Button
          aria-disabled={isBusy}
          aria-describedby={`${id}-all`}
          onClick={() => run(() => answerJoining(true))}
        >
          {t('account.joinAll')}
        </Button>
        <p id={`${id}-all`} className="text-quiet text-sm">
          {t('account.joinAllText')}
        </p>
      </div>
      <div className="flex flex-col items-start gap-2">
        <Button
          look="second"
          aria-disabled={isBusy}
          aria-describedby={`${id}-new`}
          onClick={() => run(() => answerJoining(false))}
        >
          {t('account.joinNew')}
        </Button>
        <p id={`${id}-new`} className="text-quiet text-sm">
          {t('account.joinNewText')}
        </p>
      </div>
      <Button look="second" aria-disabled={isBusy} onClick={() => run(signOut)}>
        {t('account.signOut')}
      </Button>
      <StepProblem problem={problem} />
    </>
  );
}
