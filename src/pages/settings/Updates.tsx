import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { UpdateProgress } from '@/shared/updates/UpdateProgress';
import { useUpdates } from '@/shared/updates/UpdatesContext';

/** Whether there is a newer version, and how far it is. */
export function UpdateWords() {
  const { t } = useText();
  const words = useProblemWords();
  const { update, isAsking, isNewest, isOff, progress, problem } = useUpdates();

  if (isOff) {
    return <p className="max-w-[560px] text-quiet text-sm">{t('updates.off')}</p>;
  }
  return (
    <>
      {/* While the question is open, it says what went wrong. */}
      {problem && !isAsking && (
        <Notice kind="problem" role="alert">
          {words(problem)}
        </Notice>
      )}
      {update && <p>{t('updates.ready', update)}</p>}
      {progress && <UpdateProgress {...progress} />}
      {isNewest && !progress && (
        <p role="status" className="text-quiet text-sm">
          {t('updates.newest')}
        </p>
      )}
    </>
  );
}

/** Looks for a newer version, and installs it when the viewer says so. */
export function UpdateButtons() {
  const { t } = useText();
  const { update, isLooking, isOff, progress, look, install } = useUpdates();

  if (isOff || progress) {
    return null;
  }
  return update ? (
    <Button onClick={install}>{t('updates.now')}</Button>
  ) : (
    <Button look="second" disabled={isLooking} onClick={look}>
      {isLooking ? t('updates.checking') : t('updates.check')}
    </Button>
  );
}
