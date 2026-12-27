import {
  checkLibrary,
  chooseFolders,
  type Library,
  type LibraryCheck,
  type LibraryFolders,
  loadLibrary,
  type Problem,
  problemFrom,
} from '@/shared/bridge/library';

export type Scan =
  | { state: 'notYet' }
  | { state: 'running' }
  | { state: 'done'; check: LibraryCheck }
  | { state: 'failed'; problem: Problem };

export type LibraryState = {
  /** `undefined` until Rust answers, and `null` until folders are chosen. */
  library: Library | null | undefined;
  scan: Scan;
};

export type LibraryStore = ReturnType<typeof createLibraryStore>;

/** The library that all the pages share. */
export function createLibraryStore() {
  let state: LibraryState = { library: undefined, scan: { state: 'notYet' } };
  const listeners = new Set<() => void>();

  const change = (changes: Partial<LibraryState>) => {
    state = { ...state, ...changes };
    for (const listener of listeners) {
      listener();
    }
  };

  /** Runs one step. If Rust reports a problem, every page shows it. */
  const attempt = async (step: () => Promise<void>) => {
    try {
      await step();
      return true;
    } catch (thrown) {
      change({
        library: state.library ?? null,
        scan: { state: 'failed', problem: problemFrom(thrown) },
      });
      return false;
    }
  };

  const scan = () =>
    attempt(async () => {
      change({ scan: { state: 'running' } });
      const check = await checkLibrary();
      if (check.added + check.changed + check.removed > 0) {
        change({ library: await loadLibrary() });
      }
      change({ scan: { state: 'done', check } });
    });

  return {
    getState: () => state,

    subscribe: (listener: () => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    /** Shows what is saved at once, then looks in the folders for changes. */
    open: async () => {
      await attempt(async () => change({ library: await loadLibrary() }));
      if (state.library) {
        await scan();
      }
    },

    scan,

    /** Tells whether the folders were saved, once they are scanned. */
    choose: async (folders: LibraryFolders) => {
      change({ scan: { state: 'running' } });
      const isSaved = await attempt(async () => {
        await chooseFolders(folders);
        change({ library: await loadLibrary() });
      });
      if (isSaved) {
        await scan();
      }
      return isSaved;
    },
  };
}
