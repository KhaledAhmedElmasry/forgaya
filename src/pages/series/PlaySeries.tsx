import type { Series } from '@/shared/bridge/library';
import {
  episodesOf,
  isTouched,
  nextOf,
  placesOf,
  usePlaceWords,
  videoOf,
} from '@/shared/library/episodes';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useText } from '@/shared/text';

type PlaySeriesProps = {
  series: Series;
};

/** Plays the episode that comes next. There is no button while all of it is zipped. */
export function PlaySeries({ series }: PlaySeriesProps) {
  const { t } = useText();
  const words = usePlaceWords();

  const next = nextOf(series);
  const places = placesOf(series);
  const toPlay = places.find(({ episode }) => episode === next) ?? places[0];
  if (toPlay === undefined) {
    return null;
  }
  const { season, episode } = toPlay;
  const isStarted = next !== undefined && episodesOf(series).some(isTouched);
  const place = { episode: words.short(season, episode) };

  return (
    <PlayButton
      video={videoOf(series, season, episode)}
      watch={episode.watch}
      versions={episode.versions}
    >
      {isStarted ? t('play.continueEpisode', place) : t('play.playEpisode', place)}
    </PlayButton>
  );
}
