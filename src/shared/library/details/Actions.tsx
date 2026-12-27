import { type ReactNode, useState } from 'react';
import { type Problem, problemFrom } from '@/shared/bridge/library';
import { setWatched, type VideoKey } from '@/shared/bridge/playing';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { useLibrary } from '../LibraryContext';
import { useProblemWords } from '../useProblemWords';

type ActionsProps = {
  /** All that the title has to watch. */
  videos: VideoKey[];
  isWatched: boolean;
  /** The button that plays it. */
  children: ReactNode;
};

/** What the viewer can do with a title: play it, or mark all of it. */
export function Actions({ videos, isWatched, children }: ActionsProps) {
  const { t } = useText();
  const { reload } = useLibrary();
  const words = useProblemWords();
  const [isBusy, setBusy] = useState(false);
  const [problem, setProblem] = useState<Problem | null>(null);

  const mark = async () => {
    setBusy(true);
    setProblem(null);
    try {
      await setWatched(videos, !isWatched);
      await reload();
    } catch (thrown) {
      setProblem(problemFrom(thrown));
    } finally {
      setBusy(false);
    }
  };

  return (
    <>
      <div className="mt-[26px] grid auto-cols-[minmax(190px,max-content)] grid-flow-col auto-rows-[minmax(46px,auto)] gap-3.5">
        {children}
        <Button look="second" disabled={isBusy} onClick={mark}>
          {isWatched ? t('play.unmark') : t('play.mark')}
        </Button>
      </div>
      {problem && (
        <p role="alert" className="mt-3 wrap-anywhere">
          {words(problem)}
        </p>
      )}
    </>
  );
}
