import { useId } from 'react';
import type { SeriesSwitch } from '@/shared/bridge/news';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { Poster } from '@/shared/library/Poster';
import { seriesWithNumber } from '@/shared/library/titles';
import { useNews } from '@/shared/news/NewsContext';
import { useAttempt } from '@/shared/news/useAttempt';
import { useText } from '@/shared/text';
import { Switch } from '@/shared/ui/Switch';

type SeriesSwitchesProps = {
  switches: SeriesSwitch[];
};

/** Which series the viewer hears of. They are the same switches as on the website. */
export function SeriesSwitches({ switches }: SeriesSwitchesProps) {
  const { t } = useText();
  const { switchSeries } = useNews();
  const { attempt, problem } = useAttempt();
  const library = useSavedLibrary();
  const id = useId();

  const known = switches.flatMap(({ series, isOn, name }) => {
    const here = seriesWithNumber(library, series);
    const title = here?.title ?? name;
    return title ? [{ series, isOn, title, poster: here?.poster ?? null }] : [];
  });
  known.sort((one, other) => one.title.localeCompare(other.title));
  const unknown = switches.length - known.length;

  return (
    <section
      aria-labelledby={id}
      className="flex flex-col raised rounded-card p-6 xl:sticky xl:top-0 xl:max-h-[calc(100vh-40px)]"
    >
      <h2 id={id} className="title-part">
        {t('notifications.switches')}
      </h2>
      <p className="mt-1 text-quiet text-sm">{t('notifications.switchesText')}</p>
      {problem && <div className="mt-4">{problem}</div>}
      {switches.length === 0 && <p className="mt-5">{t('notifications.noSwitches')}</p>}
      <ul className="mt-5 grid grid-cols-[repeat(auto-fill,minmax(270px,1fr))] gap-x-8 gap-y-4 -mr-5 overflow-y-auto pr-5 pb-1 xl:overflow-y-scroll xl:pr-2">
        {known.map(({ series, isOn, title, poster }) => (
          <li key={series} className="flex items-center gap-3.5">
            <span className="h-14 w-10 shrink-0 overflow-hidden rounded-picture bg-surface">
              <Poster file={poster} icon="series" />
            </span>
            <span dir="auto" className="min-w-0 flex-1 text-left font-bold wrap-anywhere">
              {title}
            </span>
            <Switch
              isOn={isOn}
              label={t('notifications.switchOf', { title })}
              onChange={(next) => attempt(switchSeries(series, title, next))}
            />
          </li>
        ))}
      </ul>
      {unknown > 0 && (
        <p className="mt-5 text-quiet text-sm">
          {t('notifications.moreSwitches', { count: unknown })}
        </p>
      )}
    </section>
  );
}
