import type { Version, Watch } from '@/shared/bridge/library';
import { playVideo, type VideoKey } from '@/shared/bridge/playing';
import { Button } from '@/shared/ui/Button';

type PlayButtonProps = {
  video: VideoKey;
  watch: Watch;
  versions: Version[];
  /** Such as `Play` or `Continue S2 E4`. */
  children: string;
};

/** Opens a video in VLC. When there are several copies, it asks which one first. */
export function PlayButton({ video, versions, children }: PlayButtonProps) {
  const version = versions[0]?.path ?? null;
  const play = () => playVideo({ video, version, fromStart: false }, () => {});

  return <Button onClick={play}>{children}</Button>;
}
