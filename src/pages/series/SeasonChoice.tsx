import type { MissingSeason, Season } from '@/shared/bridge/library';
import { countEpisodes } from '@/shared/library/episodes';
import { useText } from '@/shared/text';
import { Choice } from '@/shared/ui/Choice';
import { useSeasonName } from './useSeasonName';

type SeasonChoiceProps = {
  /** With those that the viewer does not have. */
  seasons: Season[];
  missing: MissingSeason[];
  /** The season that shows. */
  open: Season;
  onChoose: (season: number) => void;
};

/** The seasons in one list, with how much of each there is. */
export function SeasonChoice({ seasons, missing, open, onChoose }: SeasonChoiceProps) {
  const { t } = useText();
  const nameOf = useSeasonName();
  const factsOf = useFacts(missing);

  return (
    <Choice
      label={t('series.seasons')}
      options={seasons.map((season) => ({
        id: season.number,
        number: season.number,
        name: nameOf(season),
        facts: factsOf(season),
        isQuiet: isMissing(season, missing),
      }))}
      chosen={open.number}
      onChoose={onChoose}
    />
  );
}

const isMissing = ({ number }: Season, missing: MissingSeason[]) =>
  missing.some((season) => season.isWhole && season.number === number);

/** `8 episodes, watched` */
function useFacts(missing: MissingSeason[]) {
  const { t } = useText();

  return ({ number, episodes, zips }: Season) => {
    const lacks = missing.find((season) => season.number === number);
    if (lacks?.isWhole) {
      return t('series.seasonMissing');
    }
    if (zips > 0) {
      return t('series.seasonZipped');
    }
    const count = countEpisodes(episodes);
    if (lacks) {
      return t('series.seasonEpisodesMissing', {
        episodes: count,
        missing: lacks.episodes.length,
      });
    }
    return episodes.every(({ watch }) => watch.watched)
      ? t('series.seasonWatched', { episodes: count })
      : t('count.episodes', { count });
  };
}
