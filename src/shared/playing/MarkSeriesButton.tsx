import { useState } from 'react';
import type { VideoKey } from '@/shared/bridge/playing';
import { useText } from '@/shared/text';
import { Button } from '@/shared/ui/Button';
import { Dialog } from '@/shared/ui/Dialog';
import { MarkButton } from './MarkButton';
import { usePlayingStore } from './PlayingContext';

type MarkSeriesButtonProps = {
  /** All that the series has to watch. */
  videos: VideoKey[];
  /** How many episodes that is. One file can hold several. */
  episodes: number;
  /** Whether all of them are watched now. */
  watched: boolean;
};

/** Marks a whole series by hand. It asks first, because the old marks do not come back. */
export function MarkSeriesButton({ videos, episodes, watched }: MarkSeriesButtonProps) {
  const { t } = useText();
  const { mark } = usePlayingStore();
  const [isAsking, setAsking] = useState(false);
  const stopAsking = () => setAsking(false);

  if (videos.length === 1) {
    return <MarkButton videos={videos} watched={watched} />;
  }
  const words = watched ? t('playing.markNotWatched') : t('playing.markWatched');
  return (
    <>
      <Button look="second" onClick={() => setAsking(true)}>
        {words}
      </Button>
      {isAsking && (
        <Dialog
          title={watched ? t('playing.allNotWatched') : t('playing.allWatched')}
          onClose={stopAsking}
        >
          <p className="mt-4">
            {watched
              ? t('playing.allNotWatchedText', { episodes })
              : t('playing.allWatchedText', { episodes })}
          </p>
          <div className="mt-6 flex flex-wrap gap-4">
            <Button
              look={watched ? 'danger' : 'main'}
              onClick={() => {
                stopAsking();
                mark(videos, !watched);
              }}
            >
              {words}
            </Button>
            <Button look="second" onClick={stopAsking}>
              {t('playing.cancel')}
            </Button>
          </div>
        </Dialog>
      )}
    </>
  );
}
