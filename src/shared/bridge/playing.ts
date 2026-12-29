import { Channel, invoke } from '@tauri-apps/api/core';
import type { EpisodePlace, Position, Problem, TitleKey } from './library';

// The same shapes are written in Rust in `src-tauri/src/messages/playing.rs`.

/** A movie, or one episode of a series. */
export type VideoKey = {
  title: TitleKey;
  /** `null` for a movie. */
  episode: EpisodePlace | null;
};

export type PlayRequest = {
  video: VideoKey;
  /** The path of the copy to play, or `null` when there is only one. */
  version: string | null;
  /** Goes to the beginning, even when there is a place to go on from. */
  fromStart: boolean;
};

/** What VLC does with the video. The last word is `closed` or `failed`. */
export type PlayEvent =
  | { kind: 'at'; position: Position }
  /** VLC plays it, but can not say how long it is, so no minutes are saved. */
  | { kind: 'noLength' }
  | {
      kind: 'closed';
      /** The end was reached, at 90% of the video. */
      isFinished: boolean;
      /** The episode after it, when a series goes on. */
      next: EpisodePlace | null;
    }
  | { kind: 'failed'; problem: Problem };

/**
 * Opens a video in VLC. It answers when VLC has started, and the events follow until
 * VLC is closed. A video that was open before is saved and closed first.
 */
export function playVideo(request: PlayRequest, onEvent: (event: PlayEvent) => void) {
  const events = new Channel<PlayEvent>(onEvent);
  return invoke<void>('play_video', { request, events });
}

/** Marks movies and episodes as watched or not, by hand. */
export const setWatched = (videos: VideoKey[], watched: boolean) =>
  invoke<void>('set_watched', { videos, watched });

/** Takes a title out of Continue watching. Its minutes stay. */
export const putAway = (title: TitleKey) => invoke<void>('put_away', { title });
