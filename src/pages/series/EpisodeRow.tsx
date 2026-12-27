import type { Episode } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { countEpisodes, numbersOf } from '@/shared/library/episodes';
import { Poster } from '@/shared/library/Poster';
import { useTimeWords } from '@/shared/library/useTimeWords';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useIsOpen } from '@/shared/playing/PlayingContext';
import { ProgressBar } from '@/shared/playing/ProgressBar';
import { WatchedMark } from '@/shared/playing/WatchedMark';
import { useText } from '@/shared/text';

type EpisodeRowProps = {
  video: VideoKey;
  episode: Episode;
  /** Continue plays this one. */
  isNext: boolean;
  /** The viewer marked it by hand. */
  onMark: () => void;
};

/** Quiet words. On the lighter row they would be too dark to read. */
const QUIET = 'text-info group-hover:text-text group-aria-current:text-text';

export function EpisodeRow({ video, episode, isNext, onMark }: EpisodeRowProps) {
  const { t } = useText();
  const { still, watch, versions } = episode;
  const isOpen = useIsOpen(video);
  const numbers = numbersOf(episode);
  const name =
    episode.title ?? t('episode.untitled', { count: countEpisodes([episode]), numbers });

  return (
    <li
      aria-current={isNext || undefined}
      className="group relative flex min-h-[66px] items-center rounded-item bg-surface py-2 pr-[23px] hover:bg-raised aria-current:bg-raised"
    >
      {isNext && <span className="absolute left-0 h-[38px] w-1 rounded-full bg-main" />}
      <span
        className={`w-16 shrink-0 pl-1 text-center font-bold ${QUIET} ${numbers.length > 3 ? 'text-base' : 'text-xl'}`}
      >
        {numbers}
      </span>
      <span className="relative block h-[50px] w-[90px] shrink-0 overflow-hidden rounded-control bg-raised group-hover:bg-surface group-aria-current:bg-surface">
        <Poster file={still} icon="series" />
        {watch.position && (
          <span className="absolute inset-x-0 bottom-0">
            <ProgressBar position={watch.position} />
          </span>
        )}
      </span>
      <div className="mx-5 min-w-0 flex-1">
        <p
          dir="auto"
          className="line-clamp-2 text-left font-bold text-[17px] leading-snug wrap-anywhere"
        >
          {name}
        </p>
        <Length episode={episode} />
      </div>
      {/* biome-ignore lint/a11y/useSemanticElements: a fieldset is for forms, and these are two buttons */}
      <div role="group" aria-label={name} className="flex shrink-0 items-center gap-5">
        <span
          // In a small window the two buttons stand under each other, to leave room
          // for the name.
          className={`max-[1100px]:w-min ${
            isNext || isOpen
              ? ''
              : 'opacity-0 group-focus-within:opacity-100 group-hover:opacity-100'
          }`}
        >
          <PlayButton video={video} watch={watch} versions={versions}>
            {watch.position ? t('play.continue') : t('play.play')}
          </PlayButton>
        </span>
        <WatchedMark video={video} watch={watch} name={name} onPress={onMark} />
      </div>
    </li>
  );
}

/** `45 min, 17 min left` */
function Length({ episode }: Pick<EpisodeRowProps, 'episode'>) {
  const time = useTimeWords();
  const { minutes, watch } = episode;
  const { position } = watch;
  const all = minutes ?? (position && position.length / 60);

  if (all === null) {
    return null;
  }
  return (
    <p className={`text-sm ${QUIET}`}>
      {position ? `${time.length(all)}, ${time.left(position)}` : time.length(all)}
    </p>
  );
}
