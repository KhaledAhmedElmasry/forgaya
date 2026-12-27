import type { Channel } from '@tauri-apps/api/core';
import type { Problem } from '@/shared/bridge/library';
import type { PlayEvent, PlayRequest } from '@/shared/bridge/playing';

type Play = {
  request: PlayRequest;
  /** VLC has started. */
  opens: () => void;
  refuses: (problem: Problem) => void;
  says: (event: PlayEvent) => void;
};

/**
 * Stands where Rust opens VLC. Nothing happens by itself: a test says when VLC
 * starts and what it tells, so it can also tell it late or in a strange order.
 */
export function madeUpVlc() {
  const plays: Play[] = [];

  return {
    plays,
    /** The video that was asked for last. */
    last: () => {
      const play = plays.at(-1);
      if (play === undefined) {
        throw new Error('Nothing was played yet');
      }
      return play;
    },
    play_video: (args: unknown) => {
      const { request, events } = args as {
        request: PlayRequest;
        events: Channel<PlayEvent>;
      };
      return new Promise<void>((resolve, reject) => {
        plays.push({
          request,
          opens: resolve,
          refuses: reject,
          says: (event) => events.onmessage(event),
        });
      });
    },
  };
}
