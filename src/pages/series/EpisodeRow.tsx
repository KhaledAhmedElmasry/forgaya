import { useId, useRef } from 'react';
import type { Episode } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import {
  countEpisodes,
  isKnown,
  numbersOf,
  usePlaceWords,
} from '@/shared/library/episodes';
import { Poster } from '@/shared/library/Poster';
import { useTimeWords } from '@/shared/library/useTimeWords';
import { ProgressBar } from '@/shared/playing/ProgressBar';
import { usePlay } from '@/shared/playing/usePlay';
import { WatchedMark } from '@/shared/playing/WatchedMark';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';

type EpisodeRowProps = {
  season: number;
  episode: Episode;
  video: VideoKey;
  /** What happens in it, or `undefined` while that is not known. */
  overview: string | undefined;
  /** Continue plays this one. */
  isNext: boolean;
  /** The viewer marked it by hand. */
  onMark: () => void;
};

/** Quiet words. On the lighter row they would be too dark to read. */
const QUIET = 'text-info group-hover:text-text group-aria-current:text-text';

/**
 * Shows for the row under the mouse, and for the one that the keyboard is on. A press of
 * the mouse gives a row the keyboard too, but no visible focus, so nothing stays behind
 * when the mouse leaves.
 */
const WITH_ROW =
  'opacity-0 group-hover:opacity-100 in-data-keyboard:group-has-[[data-row]:focus-visible]:opacity-100';

/** One episode. All of the row plays it, but for the circle that marks it. */
export function EpisodeRow({
  season,
  episode,
  video,
  overview,
  isNext,
  onMark,
}: EpisodeRowProps) {
  const { t } = useText();
  const place = usePlaceWords();
  const id = useId();
  const row = useRef<HTMLButtonElement>(null);
  const { still, watch, versions } = episode;
  const { isOpen, isStarted, play, question } = usePlay({ video, watch, versions });

  const numbers = numbersOf(episode);
  const name =
    episode.title ?? t('episode.untitled', { count: countEpisodes([episode]), numbers });
  const full = {
    episode: t('episode.withTitle', {
      episode: place.short(season, episode),
      title: name,
    }),
  };
  const playWords = isStarted
    ? t('play.continueEpisode', full)
    : t('play.playEpisode', full);

  return (
    // Always as high as this, so no row moves when its description comes.
    <li
      aria-current={isNext || undefined}
      className="group relative isolate flex h-24 items-center rounded-item bg-surface pr-[23px] transition-[background-color,scale] has-[[data-row]:active:not([aria-disabled=true])]:scale-[0.99] hover:bg-raised aria-current:bg-raised"
    >
      {/* It lies over the row, and what else can be pressed lies over it. */}
      <button
        ref={row}
        type="button"
        data-row
        aria-label={isOpen ? t('playing.openEpisode', full) : playWords}
        aria-describedby={overview ? `${id}-time ${id}-overview` : `${id}-time`}
        aria-disabled={isOpen}
        onClick={() => play()}
        className="absolute inset-0 z-10 rounded-item"
      />
      {isNext && <span className="absolute left-0 h-14 w-1 rounded-full bg-main" />}
      <span
        className={`w-16 shrink-0 pl-1 text-center font-bold ${QUIET} ${numbers.length > 3 ? 'text-base' : 'text-xl'}`}
      >
        {numbers}
      </span>
      <span className="relative block h-[72px] w-32 shrink-0">
        <span className="block size-full overflow-hidden rounded-control bg-raised group-hover:bg-surface group-aria-current:bg-surface">
          <Poster file={still} icon="series" />
        </span>
        {!isOpen && <MiniPlayButton />}
        {watch.position && (
          <span className="absolute inset-x-0 top-[calc(100%+4px)]">
            <ProgressBar position={watch.position} isLine />
          </span>
        )}
      </span>
      <div className="mx-5 flex min-w-0 flex-1 items-start justify-between gap-6">
        <div className="min-w-0 max-w-[640px]">
          <p
            id={`${id}-name`}
            dir="auto"
            className="line-clamp-2 text-left font-bold text-[17px] leading-[22px] wrap-anywhere"
          >
            {name}
          </p>
          {(isKnown(episode) || overview !== undefined) && (
            // It keeps the room of its two lines, also while it is not there.
            <p
              id={`${id}-overview`}
              dir="auto"
              className="mt-0.5 line-clamp-2 min-h-[38px] text-left text-sm text-text/75 leading-[19px] wrap-anywhere"
            >
              {overview}
            </p>
          )}
        </div>
        {/* In a usual window it is as wide as its longest words, so the description beside
            it keeps its lines when the episode starts. */}
        <div className="flex shrink-0 flex-col items-end gap-0.5 whitespace-nowrap text-sm leading-[22px] min-[1100px]:min-w-[156px]">
          <p id={`${id}-time`} className={QUIET}>
            <Length episode={episode} />
          </p>
          {isOpen && <p className="font-bold text-main">{t('playing.open')}</p>}
          {isStarted && !isOpen && (
            <button
              type="button"
              aria-describedby={`${id}-name`}
              onClick={() => {
                // This one goes away when the video opens.
                row.current?.focus();
                play({ fromStart: true });
              }}
              className={`relative z-20 rounded-control hover:text-main focus-visible:opacity-100 ${WITH_ROW}`}
            >
              {t('playing.fromStart')}
            </button>
          )}
        </div>
      </div>
      <span className="relative z-20 flex">
        <WatchedMark video={video} watch={watch} name={name} onPress={onMark} />
      </span>
      {question}
    </li>
  );
}

/** Only shows that the row plays. What is pressed is the row. */
function MiniPlayButton() {
  return (
    <span
      aria-hidden="true"
      className={`absolute inset-0 m-auto flex size-10 items-center justify-center rounded-full bg-main text-deep ${WITH_ROW}`}
    >
      <Icon name="play" size={20} />
    </span>
  );
}

/** `45 min, 17 min left` */
function Length({ episode: { minutes, watch } }: Pick<EpisodeRowProps, 'episode'>) {
  const time = useTimeWords();
  const { position } = watch;
  const all = minutes ?? (position && position.length / 60);

  if (all === null) {
    return null;
  }
  return position ? `${time.length(all)}, ${time.left(position)}` : time.length(all);
}
