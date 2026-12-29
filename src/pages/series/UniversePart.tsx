import { useId } from 'react';
import type { Library, MissingPart, Series, Universe } from '@/shared/bridge/library';
import { CardGrid } from '@/shared/library/cards/CardGrid';
import { SeriesCard } from '@/shared/library/cards/cards';
import { MissingCard } from '@/shared/library/cards/MissingCard';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { useText } from '@/shared/text';

type UniversePartProps = {
  series: Series;
};

/** The other series of the same story world: those that are there, and those that are missing. */
export function UniversePart({ series }: UniversePartProps) {
  const { t } = useText();
  const id = useId();
  const library = useSavedLibrary();
  const universe = library?.universes.find(({ series: keys }) =>
    keys.some((key) => isSame(key, series.key)),
  );

  if (!library || !universe) {
    return null;
  }

  const have = universe.series.length;
  return (
    <section aria-labelledby={id} className="mt-3">
      <h2 id={id} className="font-bold text-2xl">
        {t('series.universe')}
      </h2>
      <p className="mt-1 mb-5 text-info">
        {t('series.universeHolds', {
          name: universe.name,
          have,
          all: have + universe.missing.length,
        })}
      </p>
      <CardGrid>
        {othersOf(universe, series, library).map((one) =>
          'key' in one ? (
            <li key={`${one.key.name} ${one.key.year}`}>
              <SeriesCard series={one} />
            </li>
          ) : (
            <li key={`missing ${one.title} ${one.year}`}>
              <MissingCard part={one} icon="series" note={t('series.missingEpisode')} />
            </li>
          ),
        )}
      </CardGrid>
    </section>
  );
}

const isSame = (a: Series['key'], b: Series['key']) =>
  a.name === b.name && a.year === b.year;

/** Oldest first. */
function othersOf(
  { series: keys, missing }: Universe,
  opened: Series,
  library: Library,
): (Series | MissingPart)[] {
  const there = library.series.filter(
    ({ key }) => !isSame(key, opened.key) && keys.some((one) => isSame(one, key)),
  );
  return [...there, ...missing].sort((a, b) => (a.year ?? 0) - (b.year ?? 0));
}
