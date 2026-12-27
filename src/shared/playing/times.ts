import type { Position } from '@/shared/bridge/library';
import { useText } from '@/shared/text';

/** Puts times in words, for beside a `ProgressBar`. */
export function useTimeWords() {
  const { t } = useText();

  return {
    /** Such as `48 min left` or `1 h 12 left`. */
    left: ({ seconds, length }: Position) => {
      const all = Math.max(1, Math.ceil((length - seconds) / 60));
      const hours = Math.floor(all / 60);
      const minutes = all % 60;
      if (hours === 0) {
        return t('playing.minutesLeft', { minutes });
      }
      return minutes === 0
        ? t('playing.hoursLeft', { hours })
        : t('playing.hoursMinutesLeft', { hours, minutes });
    },

    /** Such as `27:40` or `1:04:09`, as a player shows it. */
    clock: (seconds: number) => {
      const hours = Math.floor(seconds / 3600);
      const minutes = Math.floor(seconds / 60) % 60;
      const rest = twoDigits(Math.floor(seconds) % 60);
      return hours === 0
        ? `${minutes}:${rest}`
        : `${hours}:${twoDigits(minutes)}:${rest}`;
    },
  };
}

const twoDigits = (number: number) => String(number).padStart(2, '0');
