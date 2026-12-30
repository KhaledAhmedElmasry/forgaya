import { type Problem, problemFrom } from '@/shared/bridge/library';
import {
  installUpdate,
  lookForUpdate,
  type Update,
  type UpdateProgress,
} from '@/shared/bridge/updates';

export type UpdatesState = {
  /** The newer version, once one was found. */
  update: Update | null;
  /** The viewer is asked about it, over the page that is open. */
  isAsking: boolean;
  /** The viewer had it looked up, and there is no newer version. */
  isNewest: boolean;
  isLooking: boolean;
  /** How far the download is, or `null` when nothing is installed. */
  progress: UpdateProgress | null;
  problem: Problem | null;
  /** This version was made without updates, so there is nothing to look for. */
  isOff: boolean;
};

export type UpdatesStore = ReturnType<typeof createUpdatesStore>;

/** Newer versions of Forgaya. Nothing is installed before the viewer says so. */
export function createUpdatesStore() {
  let state: UpdatesState = {
    update: null,
    isAsking: false,
    isNewest: false,
    isLooking: false,
    progress: null,
    problem: null,
    isOff: false,
  };
  const listeners = new Set<() => void>();

  const change = (changes: Partial<UpdatesState>) => {
    state = { ...state, ...changes };
    for (const listener of listeners) {
      listener();
    }
  };

  return {
    getState: () => state,

    subscribe: (listener: () => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    /** Looks each time Forgaya opens. The viewer did not ask, so a problem stays quiet. */
    open: async () => {
      if (state.progress !== null) {
        return;
      }
      try {
        const update = await lookForUpdate();
        if (update !== null) {
          change({ update, isAsking: true });
        }
      } catch (thrown) {
        change({ isOff: problemFrom(thrown).kind === 'updatesOff' });
      }
    },

    /** The viewer wants to know, so every answer is said. */
    look: async () => {
      change({ isLooking: true, isNewest: false, problem: null });
      try {
        const update = await lookForUpdate();
        change({ update, isNewest: update === null, isLooking: false });
      } catch (thrown) {
        change({ problem: problemFrom(thrown), isLooking: false });
      }
    },

    /** It stays in Settings, and is asked about again the next time Forgaya opens. */
    later: () => change({ isAsking: false }),

    install: async () => {
      change({ progress: { done: 0, total: null }, problem: null });
      try {
        await installUpdate((progress) => change({ progress }));
      } catch (thrown) {
        change({ progress: null, problem: problemFrom(thrown) });
      }
    },
  };
}
