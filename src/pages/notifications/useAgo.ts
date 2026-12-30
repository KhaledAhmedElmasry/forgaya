import { useText } from '@/shared/text';
import { useNow } from '@/shared/ui/useNow';

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

/** Days as the viewer counts them: yesterday begins at midnight. */
const daysBetween = (from: Date, to: Date) => {
  const dayOf = (time: Date) =>
    Date.UTC(time.getFullYear(), time.getMonth(), time.getDate());
  return Math.round((dayOf(to) - dayOf(from)) / (24 * HOUR));
};

/** Says how long ago a time was, in few words. They go on while they show. */
export function useAgo() {
  const { t } = useText();
  const now = useNow();

  return (time: number) => {
    const passed = now - time;
    const days = daysBetween(new Date(time), new Date(now));
    if (passed < MINUTE) {
      return t('notifications.now');
    }
    if (passed < HOUR) {
      return t('notifications.minutes', { count: Math.floor(passed / MINUTE) });
    }
    if (days < 1) {
      return t('notifications.hours', { count: Math.floor(passed / HOUR) });
    }
    return days < 7
      ? t('notifications.days', { count: days })
      : t('notifications.weeks', { count: Math.floor(days / 7) });
  };
}
