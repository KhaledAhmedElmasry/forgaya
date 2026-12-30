import { Link } from 'react-router';
import { usePlaceWords } from '@/shared/library/episodes';
import { Poster } from '@/shared/library/Poster';
import { linkToTitle } from '@/shared/library/titles';
import { useTimeWords } from '@/shared/library/useTimeWords';
import type { Started } from '@/shared/playing/continueList';
import { usePlayingStore } from '@/shared/playing/PlayingContext';
import { ProgressBar } from '@/shared/playing/ProgressBar';
import { usePlay } from '@/shared/playing/usePlay';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';

type ContinueCardProps = {
  started: Started;
  /** The card is about to go away, and the keyboard with it. */
  onPutAway: () => void;
};

/** A round button on the picture. It moves up with it. */
const CORNER =
  'glass-dot presses lifts absolute top-3 flex size-[38px] items-center justify-center rounded-full text-text hover:text-main';

/**
 * A wide card that says where the viewer is with a title. It opens its page. One
 * small button in its corners plays it, and one takes it out of Continue watching.
 */
export function ContinueCard({ started, onPutAway }: ContinueCardProps) {
  const { title, video, episode, watch } = started;
  const { position } = watch;
  const { t } = useText();
  const { putAway } = usePlayingStore();
  const versions = episode ? episode.versions : 'versions' in title ? title.versions : [];
  const { isOpen, play, question } = usePlay({ video, watch, versions });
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
        className="block rounded-item"
      >
        <span className="lifts framed block aspect-video rounded-item bg-surface">
          <Poster
            file={picture}
            icon={title.key.kind === 'movie' ? 'movies' : 'series'}
          />
          {position && (
            <span className="absolute inset-x-3 bottom-[11px]">
              <ProgressBar position={position} isLine />
            </span>
          )}
        </span>
        <span
          dir="auto"
          className="mt-3 block truncate text-left font-bold group-hover:text-main"
        >
          {title.title}
        </span>
        <span className="mt-0.5 block text-info text-sm">{where}</span>
      </Link>
      {/* While it plays, it would come back with the next minute. */}
      {!isOpen && (
        <>
          <button
            type="button"
            title={t('home.putAwayShort')}
            aria-label={t('home.putAway', { title: title.title })}
            onClick={() => {
              onPutAway();
              putAway(title.key);
            }}
            className={`${CORNER} left-3 opacity-0 focus-visible:opacity-100 group-hover:opacity-100`}
          >
            <Icon name="close" size={16} />
          </button>
          <button
            type="button"
            aria-label={t('home.goOn', { title: title.title })}
            onClick={() => play()}
            className={`${CORNER} right-3`}
          >
            <Icon name="play" size={17} />
          </button>
        </>
      )}
      {question}
    </div>
  );
}
