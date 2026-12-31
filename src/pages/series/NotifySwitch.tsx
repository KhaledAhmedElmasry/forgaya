import { useId } from 'react';
import type { Series } from '@/shared/bridge/library';
import { useNews } from '@/shared/news/NewsContext';
import { useAttempt } from '@/shared/news/useAttempt';
import { useText } from '@/shared/text';
import { Switch } from '@/shared/ui/Switch';

/** Whether the viewer hears of new episodes of this series, here and on the website. */
export function NotifySwitch({ series }: { series: Series }) {
  const { t } = useText();
  const { news, switchSeries } = useNews();
  const { attempt, problem } = useAttempt();
  const id = useId();
  const found = news?.switches.find((one) => one.series === series.tmdbId);

  // The website has a switch only for what is on the lists of the viewer.
  if (found === undefined) {
    return null;
  }
  return (
    <div className="ml-auto flex flex-col items-end gap-3">
      <div className="flex items-center gap-3">
        <span id={id}>{t('notifications.notifyMe')}</span>
        <Switch
          isOn={found.isOn}
          labelledBy={id}
          onChange={(isOn) => attempt(switchSeries(found.series, series.title, isOn))}
        />
      </div>
      {problem}
    </div>
  );
}
