import { useProblemWords } from '@/shared/library/useProblemWords';
import { usePlaying, usePlayingStore } from '@/shared/playing/PlayingContext';
import { ProgressBar } from '@/shared/playing/ProgressBar';
import type { OpenVideo } from '@/shared/playing/playingStore';
import { useTimeWords } from '@/shared/playing/times';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';

/** Under every page: what VLC plays, and what went wrong with it. */
export function PlayingBar() {
  const open = usePlaying((state) => state.open);
  const hasProblem = usePlaying(({ problem }) => problem !== null);

  if (open === null && !hasProblem) {
    return null;
  }
  return (
    <div className="flex shrink-0 flex-col gap-3 pt-4 pr-10 pb-[30px]">
      <PlayingProblem />
      {open !== null && <NowPlaying {...open} />}
    </div>
  );
}

function PlayingProblem() {
  const { t } = useText();
  const { closeProblem } = usePlayingStore();
  const problem = usePlaying((state) => state.problem);
  const words = useProblemWords();

  if (problem === null) {
    return null;
  }
  return (
    <div className="flex items-center justify-between gap-6 rounded-item border border-line bg-surface px-6 py-4">
      <p role="alert" className="wrap-anywhere">
        {words(problem)}
      </p>
      <Button look="second" onClick={closeProblem}>
        {t('playing.close')}
      </Button>
    </div>
  );
}

function NowPlaying({ video, title, position, hasNoLength }: OpenVideo) {
  const { t } = useText();
  const { clock } = useTimeWords();

  return (
    <section
      aria-label={t('playing.open')}
      className="overflow-hidden rounded-item border border-line bg-surface"
    >
      <div className="flex items-baseline gap-3 px-6 py-3">
        <span className="shrink-0 text-info text-sm">{t('playing.open')}</span>
        <span className="truncate font-bold">{title}</span>
        {video.episode !== null && (
          <span className="shrink-0">{t('playing.place', video.episode)}</span>
        )}
        {position !== null && (
          <span className="ml-auto shrink-0 text-info text-sm tabular-nums">
            {t('playing.timeOf', {
              time: clock(position.seconds),
              length: clock(position.length),
            })}
          </span>
        )}
      </div>
      {hasNoLength && (
        <p role="status" className="px-6 pb-3 text-sm">
          {t('playing.noLength')}
        </p>
      )}
      {position !== null && <ProgressBar position={position} />}
    </section>
  );
}
