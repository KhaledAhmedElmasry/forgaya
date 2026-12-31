import { useId } from 'react';
import { useNews } from '@/shared/news/NewsContext';
import { useAttempt } from '@/shared/news/useAttempt';
import { useText } from '@/shared/text';
import { Section } from '@/shared/ui/Section';
import { Switch } from '@/shared/ui/Switch';

/** Whether new episodes come as notifications of Windows too. */
export function DesktopNotices() {
  const { t } = useText();
  const { news, showOnDesktop } = useNews();
  const { attempt, problem } = useAttempt();
  const id = useId();

  // Without them there is nothing to show.
  if (!news?.canNotify) {
    return null;
  }
  return (
    <Section isBeside title={t('notifications.title')}>
      <div className="flex flex-col gap-4 raised rounded-card p-6">
        <div className="flex items-center justify-between gap-6">
          <div>
            <p id={`${id}-name`} className="font-bold">
              {t('notifications.onDesktop')}
            </p>
            <p id={`${id}-text`} className="mt-0.5 text-quiet text-sm">
              {t('notifications.onDesktopText')}
            </p>
          </div>
          <Switch
            isOn={news.isOnDesktop}
            labelledBy={`${id}-name`}
            describedBy={`${id}-text`}
            onChange={(shows) => attempt(showOnDesktop(shows))}
          />
        </div>
        {problem}
      </div>
    </Section>
  );
}
