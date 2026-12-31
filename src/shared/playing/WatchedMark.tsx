import { useState } from 'react';
import type { Watch } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';
import { usePlayingStore } from './PlayingContext';

type WatchedMarkProps = {
  video: VideoKey;
  watch: Watch;
  /** The name of the video, for a screen reader. */
  name: string;
  onPress?: () => void;
};

/** A circle with a tick when the video is watched. Pressing it changes that. */
export function WatchedMark({
  video,
  watch: { watched },
  name,
  onPress,
}: WatchedMarkProps) {
  const { t } = useText();
  const { mark } = usePlayingStore();
  // A page that opens has many of these, and they must not all move then.
  const [isPressed, setIsPressed] = useState(false);

  return (
    <button
      type="button"
      aria-pressed={watched}
      aria-label={name}
      title={watched ? t('playing.markNotWatched') : t('playing.markWatched')}
      onClick={() => {
        setIsPressed(true);
        onPress?.();
        mark([video], !watched);
      }}
      className="presses flex size-[30px] shrink-0 items-center justify-center rounded-full border-2 border-muted text-deep hover:border-text aria-pressed:border-text aria-pressed:bg-text"
    >
      {watched && (
        <span className={isPressed ? 'animate-tick' : ''}>
          <Icon name="tick" size={18} />
        </span>
      )}
    </button>
  );
}
