import { useMemo } from 'react';
import type { Library } from '@/shared/bridge/library';
import { MovieCard, SeriesCard, SetCard } from '@/shared/library/cards/cards';
import { useLibrary, useSavedLibrary } from '@/shared/library/LibraryContext';
import { linkToTitle, moviesOf } from '@/shared/library/titles';
import { continueList } from '@/shared/playing/continueList';
import { useText } from '@/shared/text';
import { ButtonLink } from '@/shared/ui/Button';
import { Hero } from '@/shared/ui/Hero';
import { ContinueWatching } from './ContinueWatching';
import { newestMovies, newestSeries } from './newestFirst';
import { Shelf } from './Shelf';
import { StartedBanner } from './StartedBanner';
import { TitlesNotice } from './TitlesNotice';

export function HomePage() {
  const library = useSavedLibrary();
  const started = useMemo(() => (library ? continueList(library) : []), [library]);
  const [last] = started;

  return (
    <div className="flex min-h-full flex-col gap-8">
      {last ? <StartedBanner started={last} /> : <LibraryBanner />}
      <TitlesNotice />
      {library !== undefined && <ContinueWatching started={started} />}
      {library && <NewestFiles library={library} />}
    </div>
  );
}

function NewestFiles({ library }: { library: Library }) {
  const { t } = useText();
  const movies = useMemo(() => newestMovies(library.movies), [library.movies]);
  const series = useMemo(() => newestSeries(library.series), [library.series]);

  return (
    <>
      {movies.length > 0 && (
        <Shelf
          title={t('movies.title')}
          to="/movies"
          toLabel={t('movies.all')}
          items={movies}
          keyOf={(card) => ('set' in card ? card.set.id : card.movie.path)}
        >
          {(card) =>
            'set' in card ? <SetCard set={card.set} /> : <MovieCard movie={card.movie} />
          }
        </Shelf>
      )}
      {series.length > 0 && (
        <Shelf
          title={t('series.title')}
          to="/series"
          toLabel={t('series.all')}
          items={series}
          keyOf={({ key }) => linkToTitle(key)}
        >
          {(one) => <SeriesCard series={one} />}
        </Shelf>
      )}
    </>
  );
}

function LibraryBanner() {
  const { t } = useText();
  const { library, scan } = useLibrary();

  // Rust answers in a moment. Words that change at once would only flicker.
  if (library === undefined) {
    return <Hero isPage picture={null} title="" text="" />;
  }

  if (library === null) {
    return (
      <Hero isPage picture={null} title={t('home.emptyTitle')} text={t('home.emptyText')}>
        <ButtonLink to="/folders">{t('folders.choose')}</ButtonLink>
      </Hero>
    );
  }

  const movies = moviesOf(library.movies).length;
  const isEmpty = movies + library.series.length === 0;
  return (
    <Hero
      isPage
      picture={null}
      title={
        isEmpty && scan.state === 'running'
          ? t('home.scanningTitle')
          : t('home.readyTitle')
      }
      text={t('home.readyText', {
        movies,
        series: library.series.length,
      })}
    />
  );
}
