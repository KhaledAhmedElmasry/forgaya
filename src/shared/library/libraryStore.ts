import {
  checkLibrary,
  chooseFolders,
  type Library,
  type LibraryCheck,
  type LibraryFolders,
  loadLibrary,
  type Problem,
  problemFrom,
  type TitleKey,
} from '@/shared/bridge/library';
import {
  forgetTmdbKey,
  hasTmdbKey,
  keepName,
  type MatchProgress,
  matchTitles,
  pickTitle,
  saveTmdbKey,
} from '@/shared/bridge/titles';

export type Scan =
  | { state: 'notYet' }
  | { state: 'running' }
  | { state: 'done'; check: LibraryCheck }
  | { state: 'failed'; problem: Problem };

/** The search for names and posters. */
export type Matching =
  | { state: 'idle' }
  | { state: 'running'; progress: MatchProgress }
  | { state: 'failed'; problem: Problem };

export type LibraryState = {
  /** `undefined` until Rust answers, and `null` until folders are chosen. */
  library: Library | null | undefined;
  scan: Scan;
  /** `undefined` until Rust answers. */
  hasKey: boolean | undefined;
  matching: Matching;
};

/** Puts a change in the library. What stays the same has to stay the same object. */
export type LibraryChange = (library: Library) => Library;

export type LibraryStore = ReturnType<typeof createLibraryStore>;

/** How often new names and posters show while they are still being found. */
const SHOW_EVERY = 3000;

const IDLE: Matching = { state: 'idle' };

/** A key that is gone is asked for again. Every other problem is said. */
const stoppedBy = (problem: Problem): Partial<LibraryState> =>
  problem.kind === 'noKey'
    ? { hasKey: false, matching: IDLE }
    : { matching: { state: 'failed', problem } };

/** The library that all the pages share. */
export function createLibraryStore() {
  let state: LibraryState = {
    library: undefined,
    scan: { state: 'notYet' },
    hasKey: undefined,
    matching: IDLE,
  };
  const listeners = new Set<() => void>();

  const change = (changes: Partial<LibraryState>) => {
    state = { ...state, ...changes };
    for (const listener of listeners) {
      listener();
    }
  };

  /** The library as Rust gave it. */
  let saved: Library | null | undefined;
  /** What the viewer already sees, and Rust did not give yet. */
  const ahead = new Map<object, LibraryChange>();
  const show = (library: Library | null | undefined, changes?: Partial<LibraryState>) => {
    saved = library;
    change({
      ...changes,
      library: library && [...ahead.values()].reduce((shown, put) => put(shown), library),
    });
  };

  let loads = 0;
  let shown = 0;
  /** Shows what is saved now. A slow answer never replaces a newer one. */
  const refresh = async () => {
    loads += 1;
    const load = loads;
    const library = await loadLibrary();
    if (load > shown) {
      shown = load;
      show(library);
    }
  };

  /** Runs one step. If Rust reports a problem, every page shows it. */
  const attempt = async (step: () => Promise<void>) => {
    try {
      await step();
      return true;
    } catch (thrown) {
      show(saved ?? null, { scan: { state: 'failed', problem: problemFrom(thrown) } });
      return false;
    }
  };

  let runs = 0;
  /** Finds the names and posters that are missing, if there is a key. */
  const match = async () => {
    runs += 1;
    const run = runs;
    const isLast = () => run === runs;
    if (!state.hasKey || !state.library) {
      return;
    }

    let shownAt = Date.now();
    let isOver = false;
    change({ matching: { state: 'running', progress: { done: 0, total: 0 } } });
    const ending = await matchTitles((progress) => {
      // The last word on the progress can come after the end itself.
      if (isOver || !isLast()) {
        return;
      }
      change({ matching: { state: 'running', progress } });
      if (Date.now() - shownAt > SHOW_EVERY) {
        shownAt = Date.now();
        refresh().catch(() => {});
      }
    }).then(
      () => ({ matching: IDLE }),
      (thrown) => stoppedBy(problemFrom(thrown)),
    );
    isOver = true;

    if (isLast()) {
      await attempt(refresh);
    }
    // While that loaded, a new run or the end of the key can have come.
    if (isLast()) {
      change(ending);
    }
  };

  const scan = async () => {
    await attempt(async () => {
      change({ scan: { state: 'running' } });
      const check = await checkLibrary();
      if (check.added + check.changed + check.removed > 0) {
        await refresh();
      }
      change({ scan: { state: 'done', check } });
    });
    // Nobody has to wait for the names. They show as they come.
    match();
  };

  /** Looks in the folders for changes, once there are folders. */
  const lookAgain = async () => {
    if (state.library && state.scan.state !== 'running') {
      await scan();
    }
  };

  const askForKey = async () => {
    try {
      change({ hasKey: await hasTmdbKey() });
    } catch (thrown) {
      const problem = problemFrom(thrown);
      change({ hasKey: false, matching: { state: 'failed', problem } });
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

    /** Shows what is saved at once, then looks in the folders for changes. */
    open: async () => {
      await Promise.all([attempt(refresh), askForKey()]);
      await lookAgain();
    },

    lookAgain,
    scan,
    match,

    /** Shows what is saved now. If that fails, it throws why. */
    reload: refresh,

    /**
     * Shows a change before Rust gives it, on every library that comes meanwhile. The
     * `owner` puts another change in its place, or takes it away with `null`.
     */
    showAhead: (owner: object, change: LibraryChange | null) => {
      if (change === null) {
        ahead.delete(owner);
      } else {
        ahead.set(owner, change);
      }
      show(saved);
    },

    /** Tells whether the folders were saved, once they are scanned. */
    choose: async (folders: LibraryFolders) => {
      change({ scan: { state: 'running' } });
      const isSaved = await attempt(async () => {
        await chooseFolders(folders);
        await refresh();
      });
      if (isSaved) {
        await scan();
      }
      return isSaved;
    },

    forgetKey: async () => {
      runs += 1;
      try {
        await forgetTmdbKey();
        change({ hasKey: false, matching: IDLE });
      } catch (thrown) {
        change({ matching: { state: 'failed', problem: problemFrom(thrown) } });
      }
      await attempt(refresh);
    },

    // The rest throws what went wrong, for the page that asked to say it.

    saveKey: async (key: string) => {
      await saveTmdbKey(key);
      change({ hasKey: true, matching: IDLE });
      match();
    },

    /** Saves which title of TMDB a title of the viewer is. */
    pick: async (key: TitleKey, id: number) => {
      await pickTitle(key, id);
      await refresh();
      // Its large picture and its episodes are still to come.
      match();
    },

    keepName: async (key: TitleKey) => {
      await keepName(key);
      await refresh();
    },
  };
}
