import type { Watch } from '@/shared/bridge/library';
import { setWatched, type VideoKey } from '@/shared/bridge/playing';

type WatchedMarkProps = {
  video: VideoKey;
  watch: Watch;
  /** The name of the video, for a screen reader. */
  name: string;
};

/** A circle with a tick when the video is watched. Pressing it changes that. */
export function WatchedMark({ video, watch, name }: WatchedMarkProps) {
  return (
    <button
      type="button"
      aria-pressed={watch.watched}
      aria-label={name}
      onClick={() => setWatched([video], !watch.watched)}
      className="size-[26px] rounded-full border-2 border-line aria-pressed:border-main aria-pressed:bg-main"
    />
  );
}
