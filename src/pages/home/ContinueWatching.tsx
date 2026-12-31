import { useId, useRef } from 'react';
import { linkToTitle } from '@/shared/library/titles';
import type { Started } from '@/shared/playing/continueList';
import { useText } from '@/shared/text';
import { useKept } from '@/shared/visits/visit';
import { ContinueCard } from './ContinueCard';
import { useRoom } from './useRoom';

const CARD = 225;
const GAP = 22;

type ContinueWatchingProps = {
  started: Started[];
};

/** The titles that the viewer started. A button shows those that do not fit. */
export function ContinueWatching({ started }: ContinueWatchingProps) {
  const { t } = useText();
  const id = useId();
  const heading = useRef<HTMLHeadingElement>(null);
  const cards = useRef<HTMLUListElement>(null);
  const { ref, room } = useRoom<HTMLElement>(CARD, GAP);
  const [showsAll, setShowsAll] = useKept('showsAll', false);

  /** From a card that goes away, the keyboard goes on to the next one. */
  const goOnFrom = (index: number) => {
    const links = cards.current?.querySelectorAll('a');
    (links?.[index + 1] ?? links?.[index - 1] ?? heading.current)?.focus();
  };

  return (
    <section ref={ref} aria-labelledby={id} className="flex flex-col gap-[18px]">
      <div className="flex items-center justify-between">
        <h2 ref={heading} id={id} tabIndex={-1} className="title-part">
          {t('home.continueTitle')}
        </h2>
        {started.length > room && (
          <button
            type="button"
            onClick={() => setShowsAll(!showsAll)}
            className="rounded-control font-bold text-sm hover:underline hover:underline-offset-4"
          >
            {showsAll
              ? t('home.showFewer')
              : t('home.showAll', { count: started.length })}
          </button>
        )}
      </div>
      {started.length === 0 ? (
        <p className="sunk rounded-item px-6 py-5 text-quiet">
          {t('home.continueEmpty')}
        </p>
      ) : (
        <ul
          ref={cards}
          className="grid"
          style={{ gap: GAP, gridTemplateColumns: `repeat(${room}, minmax(0, 1fr))` }}
        >
          {started.slice(0, showsAll ? undefined : room).map((entry, index) => (
            <li key={linkToTitle(entry.title.key)}>
              <ContinueCard started={entry} onPutAway={() => goOnFrom(index)} />
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
