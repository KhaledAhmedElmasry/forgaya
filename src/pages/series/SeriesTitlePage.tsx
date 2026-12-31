import { Navigate } from 'react-router';
import type { Season, Series } from '@/shared/bridge/library';
import { TitleDetails } from '@/shared/library/details/TitleDetails';
import {
  countEpisodes,
  episodesOf,
  inOrder,
  isAllWatched,
  placesOf,
  videoOf,
} from '@/shared/library/episodes';
import { linkToTitle } from '@/shared/library/titles';
import { useOpenTitle } from '@/shared/library/useOpenTitle';
import { WayBack } from '@/shared/library/WayBack';
import { MarkSeriesButton } from '@/shared/playing/MarkSeriesButton';
import { useText } from '@/shared/text';
import { useKept } from '@/shared/visits/visit';
import { NotifySwitch } from './NotifySwitch';
import { PlaySeries } from './PlaySeries';
import { SeasonChoice } from './SeasonChoice';
import { SeasonPart } from './SeasonPart';
import { UniversePart } from './UniversePart';
import { useOverviews } from './useOverviews';
import { useSeasonName } from './useSeasonName';
import { useSeriesFacts } from './useSeriesFacts';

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
  const factsOf = useSeriesFacts();
  const nameOf = useSeasonName();

  const seasons = withMissing(series);
  const numbered = (number: number | null | undefined) =>
    seasons.find((season) => season.number === number);
  // Until the viewer chooses one, the page follows the episode that comes next.
  const open =
    numbered(chosen) ?? numbered(series.next?.season) ?? inOrder(series.seasons)[0];

  const watched = countEpisodes(episodesOf(series).filter(({ watch }) => watch.watched));
  return (
    <div className="flex flex-col gap-[26px]">
      <TitleDetails
        title={series}
        facts={factsOf(series, watched)}
        back={<WayBack to="/series">{t('series.all')}</WayBack>}
      >
        <WhatToDo series={series} />
      </TitleDetails>
      <div className="flex flex-col gap-[18px]">
        <div className="flex flex-wrap items-center justify-between gap-x-6 gap-y-3 empty:hidden">
          {open &&
            (seasons.length > 1 ? (
              <SeasonChoice
                seasons={seasons}
                missing={series.missing}
                open={open}
                onChoose={choose}
              />
            ) : (
              <h2 className="title-part">{nameOf(open)}</h2>
            ))}
          <NotifySwitch series={series} />
        </div>
        {open && (
          <SeasonPart
            key={open.number}
            series={series}
            season={open}
            overviewOf={overviewOf}
            // The next episode can be in another season then, but the viewer is here.
            onMark={() => choose(open.number)}
          />
        )}
      </div>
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

/** There is nothing to watch while all of it is still zipped. */
function WhatToDo({ series }: SeriesDetailsProps) {
  const episodes = placesOf(series);
  if (episodes.length === 0) {
    return null;
  }
  return (
    <>
      <PlaySeries series={series} />
      <MarkSeriesButton
        videos={episodes.map(({ season, episode }) => videoOf(series, season, episode))}
        episodes={countEpisodes(episodesOf(series))}
        watched={isAllWatched(series)}
      />
    </>
  );
}
