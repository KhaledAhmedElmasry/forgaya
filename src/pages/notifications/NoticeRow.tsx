import { type ReactNode, useId } from 'react';
import { Link } from 'react-router';
import type { NewsNotice } from '@/shared/bridge/news';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { Poster } from '@/shared/library/Poster';
import { linkToTitle, seriesWithNumber } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';
import { useAgo } from './useAgo';

/** What the website writes before the name of a series. */
const BEFORE_THE_NAME = 'New Episode: ';

/** Covers the whole row, so all of it can be pressed. */
const WHOLE_ROW = 'after:absolute after:inset-0 after:rounded-item';

type NoticeRowProps = {
  notice: NewsNotice;
  /** The name of its series in the account. */
  name: string | null | undefined;
  /** It is `undefined` while the viewer does not choose. */
  isChosen: boolean | undefined;
  onChoose: () => void;
  onRead: () => void;
  onDelete: () => void;
};

/** One new episode. It is sunk once the viewer has seen it. */
export function NoticeRow({
  notice,
  name,
  isChosen,
  onChoose,
  onRead,
  onDelete,
}: NoticeRowProps) {
  const { t } = useText();
  const series = seriesWithNumber(useSavedLibrary(), notice.series);
  const ago = useAgo();
  const id = useId();
  const title = series?.title ?? name ?? notice.title.replace(BEFORE_THE_NAME, '');
  const { isRead } = notice;
  const isChoosing = isChosen !== undefined;

  const read = () => {
    if (!isRead) {
      onRead();
    }
  };
  const words = (children: ReactNode) => {
    if (isChoosing) {
      return (
        <label htmlFor={id} className={WHOLE_ROW}>
          {children}
        </label>
      );
    }
    return series ? (
      <Link
        to={linkToTitle(series.key)}
        draggable={false}
        onClick={read}
        className={WHOLE_ROW}
      >
        {children}
      </Link>
    ) : (
      <button type="button" onClick={read} className={`text-left ${WHOLE_ROW}`}>
        {children}
      </button>
    );
  };

  return (
    <li
      className={`relative flex animate-rise items-center gap-[18px] rounded-item p-2.5 pr-4 hover:brightness-110 ${
        isRead ? 'sunk' : 'raised'
      }`}
    >
      {isChoosing && (
        <input
          id={id}
          type="checkbox"
          checked={isChosen}
          onChange={onChoose}
          className="ml-1 size-5 shrink-0 accent-main"
        />
      )}
      <div className="h-16 w-28 shrink-0 overflow-hidden rounded-picture bg-surface">
        <Poster file={series?.backdrop ?? series?.poster ?? null} icon="series" />
      </div>
      <div className="min-w-0 flex-1">
        <p dir="auto" className="text-left font-bold wrap-anywhere">
          {words(title)}
        </p>
        <p dir="auto" className="text-left wrap-anywhere">
          <WhatHappened notice={notice} />
        </p>
      </div>
      <p className="shrink-0 text-right text-quiet text-sm">
        {ago(notice.madeAt)}
        {!isRead && (
          <span className="block font-bold text-text">{t('notifications.new')}</span>
        )}
      </p>
      {!isChoosing && (
        <button
          type="button"
          aria-label={t('notifications.delete')}
          onClick={onDelete}
          className="presses relative z-10 grid size-10 shrink-0 place-items-center rounded-full text-quiet hover:bg-text/10 hover:text-text"
        >
          <Icon name="close" size={16} />
        </button>
      )}
    </li>
  );
}

/** The same words as in a notification of Windows, which Rust writes. */
function WhatHappened({ notice }: { notice: NewsNotice }) {
  const { t } = useText();
  const { season, episode, episodeName: name, words } = notice;

  if (season === null || episode === null) {
    return words;
  }
  if (episode === 1) {
    return name
      ? t('notifications.seasonStartsNamed', { season, name })
      : t('notifications.seasonStarts', { season });
  }
  return name
    ? t('notifications.episodeOutNamed', { season, episode, name })
    : t('notifications.episodeOut', { season, episode });
}
