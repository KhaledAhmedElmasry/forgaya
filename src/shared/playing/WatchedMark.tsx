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

  return (
    <button
      type="button"
      aria-pressed={watched}
      aria-label={name}
      title={watched ? t('playing.markNotWatched') : t('playing.markWatched')}
      onClick={() => {
        onPress?.();
        mark([video], !watched);
      }}
      className="flex size-[26px] shrink-0 items-center justify-center rounded-full border-2 border-line text-deep hover:border-main aria-pressed:border-main aria-pressed:bg-main"
    >
      {watched && <Icon name="tick" />}
    </button>
  );
}
