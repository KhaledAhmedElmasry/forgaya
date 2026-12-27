import { useId, useState } from 'react';
import { Link } from 'react-router';
import type { Episode, Season, Series } from '@/shared/bridge/library';
import { Poster } from '@/shared/library/Poster';
import { linkToTitle, needsHelp } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { Icon } from '@/shared/ui/Icon';

type SeriesRowProps = {
  series: Series;
};

/** A series that opens to show its seasons. */
export function SeriesRow({ series }: SeriesRowProps) {
  const { t } = useText();
  const id = useId();
  const [isOpen, setOpen] = useState(false);

  const seasons = series.seasons.length;
  const episodes = series.seasons.flatMap((season) => season.episodes).length;

  return (
    <li className="rounded-card border border-line bg-surface">
      <button
        type="button"
        aria-expanded={isOpen}
        aria-controls={id}
        onClick={() => setOpen(!isOpen)}
        className="flex w-full items-center gap-4 rounded-card px-5 py-3 text-left hover:bg-raised"
      >
        <span className={`text-info ${isOpen ? 'rotate-90' : ''}`}>
          <Icon name="next" size={18} />
        </span>
        <span className="h-[66px] w-11 shrink-0 overflow-hidden rounded-control bg-raised">
          <Poster file={series.poster} icon="series" />
        </span>
        <span className="min-w-0 font-bold text-[17px] wrap-anywhere">
          {series.title}
        </span>
        {series.year !== null && <span className="text-info text-sm">{series.year}</span>}
        {needsHelp(series) && (
          <span className="shrink-0 text-main text-sm">{t('help.needs')}</span>
        )}
        <span className="ml-auto shrink-0 text-info text-sm">
          {episodes === 0
            ? t('series.holdsZips', { seasons })
            : t('series.holds', { seasons, episodes })}
        </span>
      </button>
      {isOpen && (
        <div id={id} className="flex flex-col gap-5 px-5 pt-2 pb-5">
          {series.seasons.map((season) => (
            <SeasonPart key={season.number} season={season} />
          ))}
          <p>
            <Link
              to={linkToTitle(series.key)}
              draggable={false}
              className="font-bold text-main text-sm hover:text-text"
            >
              {t('series.findRight')}
            </Link>
          </p>
        </div>
      )}
    </li>
  );
}

type SeasonPartProps = {
  season: Season;
};

function SeasonPart({ season }: SeasonPartProps) {
  const { t } = useText();
  const id = useId();

  return (
    <section aria-labelledby={id}>
      <h2 id={id} className="font-bold">
        {season.number === 0
          ? t('series.specials')
          : t('series.season', { number: season.number })}
      </h2>
      {season.zips > 0 ? (
        <p className="mt-2 text-info">{t('series.zipped', { count: season.zips })}</p>
      ) : (
        <ol className="mt-2 flex flex-wrap gap-2">
          {season.episodes.map((episode) => (
            <li
              key={episode.first}
              className="min-w-10 rounded-control bg-raised px-2.5 py-1.5 text-center text-sm"
            >
              {numbersOf(episode)}
            </li>
          ))}
        </ol>
      )}
    </section>
  );
}

const numbersOf = ({ first, last }: Episode) =>
  first === last ? `${first}` : `${first}–${last}`;
