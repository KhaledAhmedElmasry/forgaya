import { Link } from 'react-router';
import { usePlaceWords } from '@/shared/library/episodes';
import { Poster } from '@/shared/library/Poster';
import { linkToTitle } from '@/shared/library/titles';
import { useTimeWords } from '@/shared/library/useTimeWords';
import type { Started } from '@/shared/playing/continueList';
import { useIsOpen, usePlayingStore } from '@/shared/playing/PlayingContext';
import { ProgressBar } from '@/shared/playing/ProgressBar';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';

type ContinueCardProps = {
  started: Started;
  /** The card is about to go away, and the keyboard with it. */
  onPutAway: () => void;
};

/**
 * A wide card that says where the viewer is with a title. It opens its page. A small
 * button in its corner takes the title out of Continue watching.
 */
export function ContinueCard({ started, onPutAway }: ContinueCardProps) {
  const { title, video, episode, watch } = started;
  const { position } = watch;
  const { t } = useText();
  const { putAway } = usePlayingStore();
  const isOpen = useIsOpen(video);
  const place = usePlaceWords();
  const time = useTimeWords();

  const where =
    episode && video.episode
      ? place.short(video.episode.season, episode)
      : position && time.left(position);
  const picture = episode?.still ?? title.backdrop ?? title.poster;

  return (
    <div className="group relative">
      <Link
        to={linkToTitle(title.key)}
        aria-label={`${title.title} ${where}`}
        draggable={false}
        className="block rounded-card"
      >
        <span className="lifts relative block aspect-[271/140] overflow-hidden rounded-card bg-surface">
          <Poster
            file={picture}
            icon={title.key.kind === 'movie' ? 'movies' : 'series'}
          />
          {position && (
            <span className="absolute inset-x-0 bottom-0">
              <ProgressBar position={position} />
            </span>
          )}
        </span>
        <span
          dir="auto"
          className="mt-1.5 block truncate text-left font-bold group-hover:text-main"
        >
          {title.title}
        </span>
        <span className="block text-info text-sm">{where}</span>
      </Link>
      {/* While it plays, it would come back with the next minute. */}
      {!isOpen && (
        <button
          type="button"
          title={t('home.putAwayShort')}
          aria-label={t('home.putAway', { title: title.title })}
          onClick={() => {
            onPutAway();
            putAway(title.key);
          }}
          className="presses absolute top-2 right-2 flex size-8 items-center justify-center rounded-full bg-deep/75 text-text opacity-0 hover:bg-deep hover:text-main focus-visible:opacity-100 group-hover:opacity-100"
        >
          <Icon name="close" size={16} />
        </button>
      )}
    </div>
  );
}
