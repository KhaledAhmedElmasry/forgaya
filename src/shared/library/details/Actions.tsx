import type { ReactNode } from 'react';
import type { VideoKey } from '@/shared/bridge/playing';
import { MarkButton } from '@/shared/playing/MarkButton';

type ActionsProps = {
  /** All that the title has to watch. */
  videos: VideoKey[];
  isWatched: boolean;
  /** The button that plays it. */
  children: ReactNode;
};

/** What the viewer can do with a title: play it, or mark all of it. */
export function Actions({ videos, isWatched, children }: ActionsProps) {
  return (
    <div className="mt-[26px] flex flex-wrap items-center gap-3.5 [--button-height:46px] [--button-width:190px]">
      {children}
      <MarkButton videos={videos} watched={isWatched} />
    </div>
  );
}
