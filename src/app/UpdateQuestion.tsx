import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Dialog } from '@/shared/ui/Dialog';
import { Notice } from '@/shared/ui/Notice';
import { UpdateProgress } from '@/shared/updates/UpdateProgress';
import { useUpdates } from '@/shared/updates/UpdatesContext';

/** Asks about a newer version that was found when Forgaya opened. */
export function UpdateQuestion() {
  const { t } = useText();
  const { update, isAsking, progress, problem, install, later } = useUpdates();
  const words = useProblemWords();

  if (update === null || !isAsking) {
    return null;
  }
  return (
    <Dialog title={t('updates.readyTitle', update)} onClose={later}>
      <div className="mt-4 flex flex-col gap-6">
        <p>{t('updates.text')}</p>
        {problem && (
          <Notice kind="problem" role="alert">
            {words(problem)}
          </Notice>
        )}
        {progress ? (
          <UpdateProgress {...progress} />
        ) : (
          <div className="flex gap-3">
            <Button onClick={install}>{t('updates.now')}</Button>
            <Button look="second" onClick={later}>
              {t('updates.later')}
            </Button>
          </div>
        )}
      </div>
    </Dialog>
  );
}
