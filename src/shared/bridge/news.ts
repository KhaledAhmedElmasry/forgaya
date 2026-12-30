import { invoke } from '@tauri-apps/api/core';

// The same shapes are written in Rust in `src-tauri/src/messages`.

/** New episodes that TrackIt tells of. The list and the switches are those of the website. */
export type News = {
  /** Whether there is an account, and its website can do this. */
  canNotify: boolean;
  /** Also counts those that are too old for the list. */
  unread: number;
  /** The newest first. */
  notices: NewsNotice[];
  switches: SeriesSwitch[];
  /** Whether new ones come as notifications of Windows too. */
  isOnDesktop: boolean;
};

export type NewsNotice = {
  id: string;
  /** The number of the series in TMDB, or `null` if it is about none. */
  series: number | null;
  /** In the words of the website. */
  title: string;
  words: string;
  season: number | null;
  episode: number | null;
  episodeName: string | null;
  isRead: boolean;
  /** Milliseconds since 1970. */
  madeAt: number;
};

/** Whether the viewer hears of new episodes of a series in the account. */
export type SeriesSwitch = {
  series: number;
  isOn: boolean;
  /** An older TrackIt does not say it. */
  name: string | null;
};

export type Which = 'all' | { these: string[] };

/** Gives the news as they are now. Every change comes as an event of the account. */
export const loadNews = () => invoke<News>('news');

export const markRead = (which: Which) => invoke<void>('mark_read', { which });

export const deleteNotices = (which: Which) => invoke<void>('delete_notices', { which });

/** Turns the switch here and on the website. */
export const switchSeries = (series: number, name: string, isOn: boolean) =>
  invoke<void>('switch_series', { series, name, isOn });

export const showOnDesktop = (shows: boolean) =>
  invoke<void>('show_on_desktop', { shows });
