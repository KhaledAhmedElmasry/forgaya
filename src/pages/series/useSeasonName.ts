import type { Season } from '@/shared/bridge/library';
import { isSpecials } from '@/shared/library/episodes';
import { useText } from '@/shared/text';

export function useSeasonName() {
  const { t } = useText();

  return (season: Season) =>
    isSpecials(season)
      ? t('series.specials')
      : t('series.season', { number: season.number });
}
