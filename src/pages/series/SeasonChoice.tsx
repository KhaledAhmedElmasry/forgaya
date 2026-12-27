import type { Season } from '@/shared/bridge/library';
import { useText } from '@/shared/text';
import { useSeasonName } from './useSeasonName';

type SeasonChoiceProps = {
  seasons: Season[];
  /** The number of the season that shows. */
  open: number;
  onChoose: (season: number) => void;
};

export function SeasonChoice({ seasons, open, onChoose }: SeasonChoiceProps) {
  const { t } = useText();
  const nameOf = useSeasonName();

  return (
    // biome-ignore lint/a11y/useSemanticElements: a fieldset is for forms, and this only switches what shows
    <div role="group" aria-label={t('series.seasons')} className="flex flex-wrap gap-3">
      {seasons.map((season) => (
        <button
          key={season.number}
          type="button"
          aria-pressed={season.number === open}
          onClick={() => onChoose(season.number)}
          className="h-[38px] min-w-[118px] rounded-full bg-surface px-6 text-[15px] hover:bg-raised aria-pressed:bg-second aria-pressed:font-bold"
        >
          {nameOf(season)}
        </button>
      ))}
    </div>
  );
}
