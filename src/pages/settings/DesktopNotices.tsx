import { useId } from 'react';
import { useNews } from '@/shared/news/NewsContext';
import { useAttempt } from '@/shared/news/useAttempt';
import { useText } from '@/shared/text';
import { Switch } from '@/shared/ui/Switch';
import { Part, Row } from './Part';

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
    <Part title={t('notifications.title')}>
      <Row
        action={
          <Switch
            isOn={news.isOnDesktop}
            labelledBy={`${id}-name`}
            describedBy={`${id}-text`}
            onChange={(shows) => attempt(showOnDesktop(shows))}
          />
        }
      >
        <p id={`${id}-name`} className="font-bold">
          {t('notifications.onDesktop')}
        </p>
        <p id={`${id}-text`} className="text-quiet text-sm">
          {t('notifications.onDesktopText')}
        </p>
      </Row>
      {problem}
    </Part>
  );
}
