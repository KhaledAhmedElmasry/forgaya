import { useEffect, useState } from 'react';
import type { SyncState } from '@/shared/bridge/account';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { useText } from '@/shared/text';
import { Notice } from '@/shared/ui/Notice';

type SyncLineProps = {
  sync: SyncState;
  /** The viewer asked for this sync, so a screen reader says what comes of it. */
  isAsked: boolean;
};

/** Whether everything is the same here and in the account, and since when. */
export function SyncLine({ sync, isAsked }: SyncLineProps) {
  const { t } = useText();
  const words = useProblemWords();

  return (
    <div role={isAsked ? 'status' : undefined} className="flex flex-col gap-2">
      {sync.state === 'failed' && (
        <div className="max-w-2xl">
          <Notice kind="problem">
            {words(sync.problem)} {t('account.triesAgain')}
          </Notice>
        </div>
      )}
      <p className="text-info text-sm">
        {sync.state === 'running' ? (
          t('account.syncing')
        ) : (
          <LastSync at={sync.at} isSame={sync.state === 'done'} />
        )}
      </p>
    </div>
  );
}

type LastSyncProps = {
  at: number | null;
  isSame: boolean;
};

function LastSync({ at, isSame }: LastSyncProps) {
  const { t } = useText();
  const since = useSince();

  if (at === null) {
    return t('account.notSynced');
  }
  const checked = since(at);
  return isSame ? t('account.same', { checked }) : checked;
}

/** Says how long ago a time was. The words go on while they show. */
function useSince() {
  const { t } = useText();
  const now = useNow();

  return (at: number) => {
    const minutes = Math.floor((now / 1000 - at) / 60);
    const hours = Math.floor(minutes / 60);
    if (minutes < 1) {
      return t('account.syncedNow');
    }
    if (hours < 1) {
      return t('account.syncedMinutes', { count: minutes });
    }
    return hours < 24
      ? t('account.syncedHours', { count: hours })
      : t('account.syncedDays', { count: Math.floor(hours / 24) });
  };
}

/** How often the words are looked at again, in milliseconds. */
const LOOK_EVERY = 10_000;

/** The time, which goes on while it shows. */
function useNow() {
  const [now, setNow] = useState(Date.now);

  useEffect(() => {
    const clock = setInterval(() => setNow(Date.now()), LOOK_EVERY);
    return () => clearInterval(clock);
  }, []);

  return now;
}
