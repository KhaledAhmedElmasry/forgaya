import {
  type Position,
  type Problem,
  problemFrom,
  type TitleKey,
} from '@/shared/bridge/library';
import {
  type PlayEvent,
  type PlayRequest,
  playVideo,
  putAway,
  setWatched,
  type VideoKey,
} from '@/shared/bridge/playing';
import type { LibraryChange, LibraryStore } from '@/shared/library/libraryStore';
import { findTitle } from '@/shared/library/titles';
import { isSameVideo, markedAs, playingAt, putAwayFrom } from './watches';

/** The video that VLC plays. */
export type OpenVideo = {
  video: VideoKey;
  /** The name of the movie or the series, as it was when the video started. */
  title: string;
  /** `null` until VLC says where it is. */
  position: Position | null;
  /** It is damaged, so its minutes can not be saved. */
  hasNoLength: boolean;
};

export type PlayingState = {
  open: OpenVideo | null;
  /** The episode to offer, after the one before it was finished. */
  next: VideoKey | null;
  /** Why something could not be played or marked. */
  problem: Problem | null;
};

export type PlayingStore = ReturnType<typeof createPlayingStore>;

/** What is known about one time that VLC was asked to play something. */
type Session = {
  now: OpenVideo;
  /** The second that the library shows. */
  shownAt: number | null;
  isSilent: boolean;
  /** The viewer marked it as watched since it is open, so its minutes do not count. */
  isMarked: boolean;
  untilSilent?: ReturnType<typeof setTimeout>;
};

/** How far the video goes, in seconds, before the library shows its new place. */
const SHOW_EVERY = 60;

/**
 * VLC tells its place every few seconds. When it is silent for so long, in milliseconds,
 * its last word was lost, and nobody should wait for it.
 */
const SILENT_AFTER = 60_000;

/** What plays in VLC, for all the pages. The library follows it. */
export function createPlayingStore(library: LibraryStore) {
  let state: PlayingState = { open: null, next: null, problem: null };
  const listeners = new Set<() => void>();

  /**
   * The videos that VLC may still have open, the newest last. There are two while a
   * new one takes the place of another.
   */
  let sessions: Session[] = [];
  const newest = () => sessions.at(-1);

  const change = (changes: Partial<PlayingState> = {}) => {
    const session = newest();
    const open = session && !session.isSilent ? session.now : null;
    state = { ...state, ...changes, open };
    for (const listener of listeners) {
      listener();
    }
  };

  /** From here on, the library shows what Rust saved about these. */
  const letGo = async (over: Session[]) => {
    for (const session of over) {
      clearTimeout(session.untilSilent);
      session.shownAt = null;
    }
    try {
      await library.reload();
    } catch (thrown) {
      // Why the video failed says more than what went wrong after it.
      change({ problem: state.problem ?? problemFrom(thrown) });
    }
    for (const session of over) {
      // It can have spoken again while the library loaded.
      if (session.shownAt === null) {
        library.showAhead(session, null);
      }
    }
  };

  const end = (over: Session[], changes?: Partial<PlayingState>) => {
    sessions = sessions.filter((session) => !over.includes(session));
    change(changes);
    return letGo(over);
  };

  const waitForWord = (session: Session) => {
    clearTimeout(session.untilSilent);
    session.isSilent = false;
    // Without a length there is no place to tell, so its silence means nothing.
    if (!session.now.hasNoLength) {
      session.untilSilent = setTimeout(() => {
        session.isSilent = true;
        change();
        letGo([session]);
      }, SILENT_AFTER);
    }
  };

  const showPlace = (session: Session, position: Position) => {
    const { shownAt, now, isMarked } = session;
    if (isMarked) {
      return;
    }
    if (shownAt === null || Math.abs(position.seconds - shownAt) >= SHOW_EVERY) {
      session.shownAt = position.seconds;
      library.showAhead(session, playingAt(now.video, position));
    }
  };

  const hear = (session: Session, event: PlayEvent) => {
    if (!sessions.includes(session)) {
      return;
    }
    const isNewest = session === newest();
    switch (event.kind) {
      case 'at':
        session.now = { ...session.now, position: event.position, hasNoLength: false };
        waitForWord(session);
        showPlace(session, event.position);
        change();
        break;
      case 'noLength':
        session.now = { ...session.now, position: null, hasNoLength: true };
        waitForWord(session);
        change();
        break;
      case 'closed': {
        const { title } = session.now.video;
        const hasNext = isNewest && event.isFinished && event.next !== null;
        end([session], hasNext ? { next: { title, episode: event.next } } : {});
        break;
      }
      case 'failed':
        end([session], isNewest ? { problem: event.problem } : {});
        break;
    }
  };

  const nameOf = ({ title }: VideoKey) => {
    const saved = library.getState().library;
    return (saved && findTitle(saved, title)?.title) ?? title.name;
  };

  /** The videos that were pressed and that VLC has not opened yet. */
  let opening: Promise<unknown> | null = null;
  /**
   * Asks for one video after the other. Rust works on several questions at once, so
   * without this another one than the last could stay open.
   */
  const askFor = async (session: Session, request: PlayRequest) => {
    const ask = () => playVideo(request, (event) => hear(session, event));
    const asked = opening === null ? ask() : opening.then(ask);
    const over = asked.catch(() => {});
    opening = over;
    try {
      await asked;
    } finally {
      if (opening === over) {
        opening = null;
      }
    }
  };

  /** These are saved one after the other, because the last one counts. */
  let saving = Promise.resolve();
  /** Shows a change at once, and takes it back if it can not be saved. */
  const saveAhead = (put: LibraryChange, save: () => Promise<void>, undo = () => {}) => {
    const owner = {};
    change({ problem: null });
    library.showAhead(owner, put);
    saving = saving.then(async () => {
      try {
        await save();
        await library.reload();
      } catch (thrown) {
        undo();
        change({ problem: problemFrom(thrown) });
      }
      library.showAhead(owner, null);
    });
    return saving;
  };

  return {
    getState: () => state,

    subscribe: (listener: () => void) => {
      listeners.add(listener);
      return () => {
        listeners.delete(listener);
      };
    },

    play: async (request: PlayRequest) => {
      const { video } = request;
      if (state.open && isSameVideo(state.open.video, video)) {
        return;
      }
      const before = sessions;
      const session: Session = {
        now: { video, title: nameOf(video), position: null, hasNoLength: false },
        shownAt: null,
        isSilent: false,
        isMarked: false,
      };
      sessions = [...sessions, session];
      waitForWord(session);
      change({ next: null, problem: null });

      try {
        await askFor(session, request);
      } catch (thrown) {
        // The video before it can still be open, and then it is the newest again.
        hear(session, { kind: 'failed', problem: problemFrom(thrown) });
        return;
      }
      // VLC has one video open, so by now Rust has saved and closed the others.
      const over = before.filter((one) => sessions.includes(one));
      if (over.length > 0) {
        await end(over);
      }
    },

    /** Marks movies and episodes by hand. It shows at once, and goes back if it fails. */
    mark: (videos: VideoKey[], watched: boolean) => {
      if (videos.length === 0) {
        return saving;
      }
      const open = sessions.filter(({ now }) =>
        videos.some((video) => isSameVideo(video, now.video)),
      );
      const before = open.map((session) => ({ session, isMarked: session.isMarked }));
      for (const session of open) {
        session.isMarked = watched;
        session.shownAt = null;
        library.showAhead(session, null);
      }
      return saveAhead(
        markedAs(videos, watched),
        () => setWatched(videos, watched),
        () => {
          for (const { session, isMarked } of before) {
            session.isMarked = isMarked;
          }
        },
      );
    },

    /** Takes a title out of Continue watching, until it is played again. */
    putAway: (title: TitleKey) => saveAhead(putAwayFrom(title), () => putAway(title)),

    closeNext: () => change({ next: null }),
    closeProblem: () => change({ problem: null }),
  };
}
