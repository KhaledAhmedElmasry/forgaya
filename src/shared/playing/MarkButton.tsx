import type { VideoKey } from '@/shared/bridge/playing';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { usePlayingStore } from './PlayingContext';

type MarkButtonProps = {
  /** Such as a movie, or every episode of a season. */
  videos: VideoKey[];
  /** Whether all of them are watched now. Pressing it makes them the opposite. */
  watched: boolean;
  /** Other words than `Mark as watched`. */
  children?: string;
};

/** Marks a whole movie, season or series by hand. */
export function MarkButton({ videos, watched, children }: MarkButtonProps) {
  const { t } = useText();
  const { mark } = usePlayingStore();

  return (
    <Button look="second" onClick={() => mark(videos, !watched)}>
      {children ?? (watched ? t('playing.markNotWatched') : t('playing.markWatched'))}
    </Button>
  );
}
