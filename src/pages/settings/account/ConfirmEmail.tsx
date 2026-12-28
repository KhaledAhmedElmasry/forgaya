import { useText } from '@/shared/text';

/** TrackIt deletes an account that is not confirmed, so this has to be said. */
export function ConfirmEmail({ email }: { email: string }) {
  const { t } = useText();

  return (
    <p className="max-w-2xl rounded-item border border-line px-4 py-3 wrap-anywhere">
      {t('account.confirmEmail', { email })}
    </p>
  );
}
