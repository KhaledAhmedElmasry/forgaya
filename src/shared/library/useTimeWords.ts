import type { Position } from '@/shared/bridge/library';
import { useText } from '@/shared/text';

/** Puts lengths and times in words for the viewer. */
export function useTimeWords() {
  const { t } = useText();

  return {
    /** `2 h 4 min`, and never zero of them. */
    length: (all: number) => {
      const { hours, minutes } = split(Math.max(1, all));
      if (hours === 0) {
        return t('time.minutes', { minutes });
      }
      return minutes === 0
        ? t('time.hours', { hours })
        : t('time.hoursMinutes', { hours, minutes });
    },

    /** `48 min left`, and never zero of them. */
    left: ({ seconds, length }: Position) => {
      const { hours, minutes } = split(Math.max(1, (length - seconds) / 60));
      if (hours === 0) {
        return t('time.minutesLeft', { minutes });
      }
      return minutes === 0
        ? t('time.hoursLeft', { hours })
        : t('time.hoursMinutesLeft', { hours, minutes });
    },
  };
}

function split(all: number) {
  const rounded = Math.round(all);
  return { hours: Math.floor(rounded / 60), minutes: rounded % 60 };
}

/** `27:40`, or `1:02:05` after the first hour. */
export function clock(seconds: number) {
  const all = Math.floor(seconds);
  const parts = [Math.floor(all / 60) % 60, all % 60].map((part) =>
    String(part).padStart(2, '0'),
  );
  const hours = Math.floor(all / 3600);
  return hours === 0 ? parts.join(':').replace(/^0/, '') : [hours, ...parts].join(':');
}
