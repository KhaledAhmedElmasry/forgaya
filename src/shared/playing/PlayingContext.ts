import { createContext, use, useSyncExternalStore } from 'react';
import type { VideoKey } from '@/shared/bridge/playing';
import type { PlayingState, PlayingStore } from './playingStore';
import { isSameVideo } from './watches';

export const PlayingContext = createContext<PlayingStore | null>(null);

/** What can be done with VLC and with marks. It never makes a component draw again. */
export function usePlayingStore() {
  const store = use(PlayingContext);
  if (store === null) {
    throw new Error('Playing needs a PlayingContext above it');
  }
  return store;
}

/** One part of what plays. Only a change of that part draws the component again. */
export function usePlaying<Part>(part: (state: PlayingState) => Part) {
  const store = usePlayingStore();
  return useSyncExternalStore(store.subscribe, () => part(store.getState()));
}

/** Whether VLC has this video open now. */
export const useIsOpen = (video: VideoKey) =>
  usePlaying(({ open }) => open !== null && isSameVideo(open.video, video));
