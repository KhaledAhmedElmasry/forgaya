import { useState } from 'react';
import { useAccount } from '@/shared/account/AccountContext';
import type { News } from '@/shared/bridge/news';
import { useNews } from '@/shared/news/NewsContext';
import { useAttempt } from '@/shared/news/useAttempt';
import { useText } from '@/shared/text';
import { Button, ButtonLink } from '@/shared/ui/Button';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Icon } from '@/shared/ui/Icon';
import { Page } from '@/shared/ui/Page';
import { NoticeRow } from './NoticeRow';
import { SeriesSwitches } from './SeriesSwitches';

/** New episodes, in the same list as on the website, and the switches for them. */
export function NotificationsPage() {
  const { t } = useText();
  const { account } = useAccount();
  const { news } = useNews();

  if (account === undefined || news === undefined) {
    return <Page title={t('notifications.title')}>{null}</Page>;
  }
  if (news.canNotify) {
    return <NewsPage news={news} />;
  }
  const isIn = account.state === 'signedIn';
  return (
    <Page title={t('notifications.title')}>
      <EmptyState
        icon="bell"
        title={isIn ? t('notifications.notReady') : t('notifications.loggedOut')}
        text={isIn ? t('notifications.notReadyText') : t('notifications.loggedOutText')}
      >
        {!isIn && <ButtonLink to="/settings">{t('notifications.toLogIn')}</ButtonLink>}
      </EmptyState>
    </Page>
  );
}

function NewsPage({ news }: { news: News }) {
  const { t } = useText();
  const { markRead, remove } = useNews();
  const { attempt, problem } = useAttempt();
  /** Those that the viewer chose to delete, or `null` while they do not choose. */
  const [chosen, setChosen] = useState<ReadonlySet<string> | null>(null);
  const { notices } = news;
  // One that is gone meanwhile can not be deleted any more.
  const ids = notices.map(({ id }) => id).filter((id) => chosen?.has(id));

  const choose = (id: string) => {
    const next = new Set(chosen);
    if (!next.delete(id)) {
      next.add(id);
    }
    setChosen(next);
  };

  const hasNone = notices.length === 0;
  const actions =
    chosen === null ? (
      <>
        {news.unread > 0 && (
          <Button look="second" onClick={() => attempt(markRead('all'))}>
            <Icon name="tick" size={18} />
            {t('notifications.markAll')}
          </Button>
        )}
        <Button look="second" onClick={() => setChosen(new Set())}>
          {t('notifications.select')}
        </Button>
      </>
    ) : (
      <>
        <Button
          look="danger"
          disabled={ids.length === 0}
          onClick={() => {
            attempt(remove({ these: ids }));
            setChosen(null);
          }}
        >
          {t('notifications.deleteChosen', { count: ids.length })}
        </Button>
        <Button
          look="second"
          onClick={() => setChosen(new Set(notices.map(({ id }) => id)))}
        >
          {t('notifications.selectAll')}
        </Button>
        <Button look="second" onClick={() => setChosen(null)}>
          {t('notifications.done')}
        </Button>
      </>
    );

  return (
    <Page title={t('notifications.title')} actions={hasNone ? undefined : actions}>
      {problem}
      <div className="grid flex-1 items-start gap-8 xl:grid-cols-[minmax(0,1fr)_340px]">
        {hasNone ? (
          <div className="flex min-h-[340px] flex-col self-stretch">
            <EmptyState
              icon="bell"
              title={t('notifications.empty')}
              text={t('notifications.emptyText')}
            />
          </div>
        ) : (
          <ul aria-label={t('notifications.list')} className="flex flex-col gap-4">
            {notices.map((notice) => (
              <NoticeRow
                key={notice.id}
                notice={notice}
                name={news.switches.find(({ series }) => series === notice.series)?.name}
                isChosen={chosen?.has(notice.id)}
                onChoose={() => choose(notice.id)}
                onRead={() => attempt(markRead({ these: [notice.id] }))}
                onDelete={() => attempt(remove({ these: [notice.id] }))}
              />
            ))}
          </ul>
        )}
        <SeriesSwitches switches={news.switches} />
      </div>
    </Page>
  );
}
