import { type ReactNode, useState } from 'react';
import type { Version, Watch } from '@/shared/bridge/library';
import type { VideoKey } from '@/shared/bridge/playing';
import { CopyChoice } from './CopyChoice';
import { useIsOpen, usePlayingStore } from './PlayingContext';

export type Playable = {
  video: VideoKey;
  watch: Watch;
  versions: Version[];
};

type Play = {
  /** VLC has it open now, and then `play` does nothing. */
  isOpen: boolean;
  /** There is a minute to go on from. */
  isStarted: boolean;
  play: (options?: { fromStart: boolean }) => void;
  /** Which copy to play, while that is asked. It can be drawn anywhere. */
  question: ReactNode;
};

/**
 * Opens a video in VLC, where the viewer stopped. When there are several copies, it asks
 * which one first. Only going on opens the copy that was used before without asking.
 */
export function usePlay({ video, watch, versions }: Playable): Play {
  const { play } = usePlayingStore();
  const isOpen = useIsOpen(video);
  /** What to play once a copy is chosen, or `null` when nothing is asked. */
  const [asked, setAsked] = useState<{ fromStart: boolean } | null>(null);
  const isStarted = watch.position !== null;

  const start = ({ fromStart } = { fromStart: false }) => {
    if (isOpen) {
      return;
    }
    const used = versions.find(({ path }) => path === watch.version);
    if (versions.length < 2) {
      play({ video, version: versions[0]?.path ?? null, fromStart });
    } else if (isStarted && !fromStart && used !== undefined) {
      play({ video, version: used.path, fromStart });
    } else {
      setAsked({ fromStart });
    }
  };

  const question = asked && (
    <CopyChoice
      versions={versions}
      onClose={() => setAsked(null)}
      onChoose={({ path }) => {
        setAsked(null);
        play({ video, version: path, ...asked });
      }}
    />
  );
  return { isOpen, isStarted, play: start, question };
}
