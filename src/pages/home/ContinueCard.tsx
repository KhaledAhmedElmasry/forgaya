import { Link } from 'react-router';
import { usePlaceWords } from '@/shared/library/episodes';
import { Poster } from '@/shared/library/Poster';
import { linkToTitle } from '@/shared/library/titles';
import { useTimeWords } from '@/shared/library/useTimeWords';
import type { Started } from '@/shared/playing/continueList';
import { ProgressBar } from '@/shared/playing/ProgressBar';

type ContinueCardProps = {
  started: Started;
};

/** A wide card that says where the viewer is with a title. It opens its page. */
export function ContinueCard({ started }: ContinueCardProps) {
  const { title, video, episode, watch } = started;
  const { position } = watch;
  const place = usePlaceWords();
  const time = useTimeWords();

  const where =
    episode && video.episode
      ? place.short(video.episode.season, episode)
      : position && time.left(position);
  const picture = episode?.still ?? title.backdrop ?? title.poster;

  return (
    <Link
      to={linkToTitle(title.key)}
      aria-label={`${title.title} ${where}`}
      draggable={false}
      className="group block rounded-card"
    >
      <span className="relative block aspect-[271/140] overflow-hidden rounded-card bg-surface">
        <Poster file={picture} icon={title.key.kind === 'movie' ? 'movies' : 'series'} />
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
  );
}
