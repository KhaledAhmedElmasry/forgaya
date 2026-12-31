import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';
import { UpdateProgress } from '@/shared/updates/UpdateProgress';
import { useUpdates } from '@/shared/updates/UpdatesContext';

/** Looks for a newer version, and installs it when the viewer says so. */
export function Updates() {
  const { t } = useText();
  const words = useProblemWords();
  const updates = useUpdates();
  const { update, isAsking, isNewest, isLooking, isOff, progress, problem } = updates;
  const { look, install } = updates;

  if (isOff) {
    return (
      <div className="border-line border-t pt-5">
        <p className="max-w-[640px] text-pretty text-quiet">{t('updates.off')}</p>
      </div>
    );
  }

  return (
    <div className="flex flex-col items-start gap-4 border-line border-t pt-5">
      {/* While the question is open, it says what went wrong. */}
      {problem && !isAsking && (
        <Notice kind="problem" role="alert">
          {words(problem)}
        </Notice>
      )}
      {update && <p>{t('updates.ready', update)}</p>}
      {progress ? (
        <UpdateProgress {...progress} />
      ) : (
        <div className="flex items-center gap-5">
          {update && <Button onClick={install}>{t('updates.now')}</Button>}
          <Button look="second" disabled={isLooking} onClick={look}>
            {isLooking ? t('updates.checking') : t('updates.check')}
          </Button>
          {isNewest && (
            <p role="status" className="text-quiet">
              {t('updates.newest')}
            </p>
          )}
        </div>
      )}
    </div>
  );
}
