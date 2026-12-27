import { useId } from 'react';
import { linkToTitle } from '@/shared/library/titles';
import type { Started } from '@/shared/playing/continueList';
import { useText } from '@/shared/text';
import { useKept } from '@/shared/visits/visit';
import { ContinueCard } from './ContinueCard';
import { useRoom } from './useRoom';

const CARD = 220;
const GAP = 22;

type ContinueWatchingProps = {
  started: Started[];
};

/** The titles that the viewer started. A button shows those that do not fit. */
export function ContinueWatching({ started }: ContinueWatchingProps) {
  const { t } = useText();
  const id = useId();
  const { ref, room } = useRoom<HTMLElement>(CARD, GAP);
  const [showsAll, setShowsAll] = useKept('showsAll', false);

  return (
    <section ref={ref} aria-labelledby={id} className="flex flex-col gap-2.5">
      <div className="flex items-center justify-between">
        <h2 id={id} className="font-bold text-xl">
          {t('home.continueTitle')}
        </h2>
        {started.length > room && (
          <button
            type="button"
            onClick={() => setShowsAll(!showsAll)}
            className="rounded-control font-bold text-info text-sm hover:text-main"
          >
            {showsAll
              ? t('home.showFewer')
              : t('home.showAll', { count: started.length })}
          </button>
        )}
      </div>
      {started.length === 0 ? (
        <p className="rounded-item bg-surface px-6 py-5 text-info">
          {t('home.continueEmpty')}
        </p>
      ) : (
        <ul
          className="grid"
          style={{ gap: GAP, gridTemplateColumns: `repeat(${room}, minmax(0, 1fr))` }}
        >
          {started.slice(0, showsAll ? undefined : room).map((entry) => (
            <li key={linkToTitle(entry.title.key)}>
              <ContinueCard started={entry} />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
