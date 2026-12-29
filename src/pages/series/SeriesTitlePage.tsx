import { Navigate } from 'react-router';
import type { Season, Series } from '@/shared/bridge/library';
import { Actions } from '@/shared/library/details/Actions';
import { HowFar } from '@/shared/library/details/HowFar';
import { TitleDetails } from '@/shared/library/details/TitleDetails';
import {
  countEpisodes,
  episodesOf,
  inOrder,
  isAllWatched,
  isSpecials,
  isTouched,
  nextOf,
  usePlaceWords,
  videoOf,
} from '@/shared/library/episodes';
import { useMissingWords } from '@/shared/library/missing';
import { linkToTitle } from '@/shared/library/titles';
import { useOpenTitle } from '@/shared/library/useOpenTitle';
import { WayBack } from '@/shared/library/WayBack';
import { MarkSeriesButton } from '@/shared/playing/MarkSeriesButton';
import { PlayButton } from '@/shared/playing/PlayButton';
import { useText } from '@/shared/text';
import { useKept } from '@/shared/visits/visit';
import { SeasonChoice } from './SeasonChoice';
import { SeasonPart } from './SeasonPart';
import { UniversePart } from './UniversePart';
import { useOverviews } from './useOverviews';

/** What a series is, how far the viewer is with it, and its episodes. */
export function SeriesTitlePage() {
  const { title: series, movedTo } = useOpenTitle('series');

  if (series === undefined) {
    return null;
  }
  if (series === null || !('seasons' in series)) {
    return <Navigate to={movedTo ? linkToTitle(movedTo.key) : '/series'} replace />;
  }
  return <SeriesDetails series={series} />;
}

type SeriesDetailsProps = {
  series: Series;
};

function SeriesDetails({ series }: SeriesDetailsProps) {
  const { t } = useText();
  const [chosen, choose] = useKept<number | null>('season', null);
  const overviewOf = useOverviews(series);

  const seasons = withMissing(series);
  const numbered = (number: number | null | undefined) =>
    seasons.find((season) => season.number === number);
  // Until the viewer chooses one, the page follows the episode that comes next.
  const open =
    numbered(chosen) ?? numbered(series.next?.season) ?? inOrder(series.seasons)[0];

  return (
    <div className="flex flex-col gap-8">
      <TitleDetails
        title={series}
        facts={useFacts(series)}
        back={<WayBack to="/series">{t('series.all')}</WayBack>}
      >
        <Progress series={series} />
      </TitleDetails>
      {open && (
        <div className="flex flex-col gap-5">
          {seasons.length > 1 && (
            <SeasonChoice
              seasons={seasons}
              missing={series.missing}
              open={open}
              onChoose={choose}
            />
          )}
          <SeasonPart
            key={open.number}
            series={series}
            season={open}
            hasTitle={seasons.length === 1}
            overviewOf={overviewOf}
            // The next episode can be in another season then, but the viewer is here.
            onMark={() => choose(open.number)}
          />
        </div>
      )}
      <UniversePart series={series} />
    </div>
  );
}

/** All seasons, and in their places those that are missing, with no episodes in them. */
function withMissing({ seasons, missing }: Series): Season[] {
  const whole = missing.filter(({ isWhole }) => isWhole);
  const all = [
    ...seasons,
    ...whole.map(({ number }) => ({ number, episodes: [], zips: 0 })),
  ];
  return inOrder(all.sort((a, b) => a.number - b.number));
}

function useHolds(seasons: number, episodes: number) {
  const { t } = useText();

  if (seasons === 0) {
    return t('count.episodes', { count: episodes });
  }
  return episodes === 0
    ? t('series.holdsZips', { seasons })
    : t('series.holds', { seasons, episodes });
}

/** `2021 to 2024, 3 seasons, 26 episodes, 1 season missing` */
function useFacts(series: Series) {
  const { t } = useText();
  const missing = useMissingWords().all(series);
  const facts = useYearsAndHolds(series);

  return missing === null ? facts : t('series.withMissing', { facts, missing });
}

function useYearsAndHolds(series: Series) {
  const { t } = useText();
  const { year, lastYear } = series;

  const seasons = series.seasons.filter((season) => !isSpecials(season)).length;
  const episodes = countEpisodes(episodesOf(series));
  const holds = useHolds(seasons, episodes);
  if (year === null) {
    return holds;
  }
  const years =
    lastYear === null || lastYear === year
      ? year
      : t('series.years', { from: year, to: lastYear });
  return `${years}, ${holds}`;
}

/** There is nothing to watch while all of it is still zipped. */
function Progress({ series }: SeriesDetailsProps) {
  const { t } = useText();
  const words = usePlaceWords();

  const episodes = inOrder(series.seasons).flatMap((season) =>
    season.episodes.map((episode) => ({ season: season.number, episode })),
  );
  const next = nextOf(series);
  const toPlay = episodes.find(({ episode }) => episode === next) ?? episodes[0];
  if (toPlay === undefined) {
    return null;
  }

  const seen = episodes.flatMap(({ episode }) =>
    episode.watch.watched ? [episode] : [],
  );
  const all = countEpisodes(episodesOf(series));
  const watched = countEpisodes(seen);
  const isStarted = next !== undefined && episodesOf(series).some(isTouched);
  const place = { episode: words.short(toPlay.season, toPlay.episode) };

  return (
    <>
      <HowFar done={watched} all={all}>
        {t('series.watched', { watched, all })}
      </HowFar>
      <Actions>
        <PlayButton
          video={videoOf(series, toPlay.season, toPlay.episode)}
          watch={toPlay.episode.watch}
          versions={toPlay.episode.versions}
        >
          {isStarted ? t('play.continueEpisode', place) : t('play.playEpisode', place)}
        </PlayButton>
        <MarkSeriesButton
          videos={episodes.map(({ season, episode }) => videoOf(series, season, episode))}
          episodes={all}
          watched={isAllWatched(series)}
        />
      </Actions>
    </>
  );
}
