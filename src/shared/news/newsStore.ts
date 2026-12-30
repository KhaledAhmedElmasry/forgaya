import {
  deleteNotices,
  loadNews,
  markRead,
  type News,
  type NewsNotice,
  showOnDesktop,
  switchSeries,
  type Which,
} from '@/shared/bridge/news';

export type NewsState = {
  /** `undefined` until Rust answers. What the viewer changes is in it at once. */
  news: News | undefined;
  /** Goes up each time when a notification of Windows was pressed. */
  timesOpened: number;
};

type Change = (news: News) => News;

export type NewsStore = ReturnType<typeof createNewsStore>;

/** New episodes that TrackIt tells of, for all the pages. */
export function createNewsStore() {
  let state: NewsState = { news: undefined, timesOpened: 0 };
  const listeners = new Set<() => void>();
  /** What Rust said last. */
  let told: News | undefined;
  /** What the viewer changed, and Rust has not answered yet. */
  let waiting: Change[] = [];

  const change = (changes: Partial<NewsState>) => {
    const news = told && waiting.reduce((shown, one) => one(shown), told);
    state = { ...state, news, ...changes };
    for (const listener of listeners) {
      listener();
    }
  };

  const hear = (news: News) => {
    told = news;
    change({});
  };

  /** Shows the change at once. If it does not work, it takes it back and throws why. */
  const attempt = async (one: Change, ask: () => Promise<void>) => {
    waiting = [...waiting, one];
    change({});
    try {
      await ask();
      told = told && one(told);
    } finally {
      waiting = waiting.filter((other) => other !== one);
      change({});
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

    /** Asks for the news, and hears of every change from then on. */
    open: async () => {
      const news = await loadNews().catch(() => undefined);
      // An event is newer than this answer, also when it came first.
      if (news && told === undefined) {
        hear(news);
      }
    },

    hear,

    /** The viewer pressed a notification of Windows. */
    wasOpened: () => change({ timesOpened: state.timesOpened + 1 }),

    markRead: (which: Which) =>
      attempt(
        (news) => asRead(news, which),
        () => markRead(which),
      ),

    remove: (which: Which) =>
      attempt(
        (news) => {
          const isLeft = (notice: NewsNotice) => !isMeant(which, notice);
          const read = asRead(news, which);
          return { ...read, notices: read.notices.filter(isLeft) };
        },
        () => deleteNotices(which),
      ),

    switchSeries: (series: number, name: string, isOn: boolean) =>
      attempt(
        (news) => ({
          ...news,
          switches: news.switches.map((one) =>
            one.series === series ? { ...one, isOn } : one,
          ),
        }),
        () => switchSeries(series, name, isOn),
      ),

    showOnDesktop: (shows: boolean) =>
      attempt(
        (news) => ({ ...news, isOnDesktop: shows }),
        () => showOnDesktop(shows),
      ),
  };
}

const isMeant = (which: Which, { id }: NewsNotice) =>
  which === 'all' || which.these.includes(id);

function asRead(news: News, which: Which): News {
  const seen = news.notices.filter((notice) => !notice.isRead && isMeant(which, notice));
  return {
    ...news,
    unread: which === 'all' ? 0 : Math.max(0, news.unread - seen.length),
    notices: news.notices.map((notice) =>
      seen.includes(notice) ? { ...notice, isRead: true } : notice,
    ),
  };
}
