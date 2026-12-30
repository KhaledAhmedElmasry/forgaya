import { episodeAt, usePlaceWords } from '@/shared/library/episodes';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { findTitle } from '@/shared/library/titles';
import { useProblemWords } from '@/shared/library/useProblemWords';
import { clock } from '@/shared/library/useTimeWords';
import { usePlaying, usePlayingStore } from '@/shared/playing/PlayingContext';
import { ProgressBar } from '@/shared/playing/ProgressBar';
import type { OpenVideo } from '@/shared/playing/playingStore';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Notice } from '@/shared/ui/Notice';

/** Under every page: what VLC plays, and what went wrong with it. */
export function PlayingBar() {
  const open = usePlaying((state) => state.open);
  const hasProblem = usePlaying(({ problem }) => problem !== null);

  if (open === null && !hasProblem) {
    return null;
  }
  return (
    <div className="flex shrink-0 animate-rise flex-col gap-3 pt-4 pr-10 pb-[30px]">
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
      <Notice kind="problem" role="alert">
        {words(problem)}
      </Notice>
      <Button look="second" onClick={closeProblem}>
        {t('playing.close')}
      </Button>
    </div>
  );
}

function NowPlaying(open: OpenVideo) {
  const { position, hasNoLength } = open;
  const { t } = useText();
  const { title, place } = useNames(open);

  return (
    <section
      aria-label={t('playing.open')}
      className="overflow-hidden rounded-item border border-line bg-surface"
    >
      <div className="flex items-baseline gap-3 px-6 py-3">
        <span className="shrink-0 text-info text-sm">{t('playing.open')}</span>
        <span dir="auto" className="truncate font-bold">
          {title}
        </span>
        {place !== null && <span className="shrink-0">{place}</span>}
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
        <div className="px-6 pb-3">
          <Notice kind="warning" role="status" isSmall>
            {t('playing.noLength')}
          </Notice>
        </div>
      )}
      {position !== null && <ProgressBar position={position} />}
    </section>
  );
}

/** Names it as its page does now, or as it was at the start if it left the library. */
function useNames({ video, title }: OpenVideo) {
  const library = useSavedLibrary();
  const words = usePlaceWords();
  const { episode: place } = video;
  const shown = library ? findTitle(library, video.title) : undefined;

  const episode = shown && 'seasons' in shown ? episodeAt(shown, place) : undefined;
  return {
    title: shown?.title ?? title,
    place:
      place &&
      words.short(place.season, episode ?? { first: place.episode, last: place.episode }),
  };
}
