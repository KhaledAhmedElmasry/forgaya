import { useText } from '@/shared/text';
import { Notice } from '@/shared/ui/Notice';

/** TrackIt deletes an account that is not confirmed, so this has to be said. */
export function ConfirmEmail({ email }: { email: string }) {
  const { t } = useText();

  return (
    <div className="max-w-2xl">
      <Notice kind="warning">{t('account.confirmEmail', { email })}</Notice>
    </div>
  );
}
