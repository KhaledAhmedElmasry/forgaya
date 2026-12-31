import { useDeferredValue, useLayoutEffect, useMemo, useRef } from 'react';
import { Navigate, useOutletContext } from 'react-router';
import type { Library } from '@/shared/bridge/library';
import { CardGrid } from '@/shared/library/cards/CardGrid';
import { MovieCard, SeriesCard, SetCard } from '@/shared/library/cards/cards';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { linkToTitle } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { Page } from '@/shared/ui/Page';
import { Section } from '@/shared/ui/Section';
import { type Found, findTitles, listNames } from './findTitles';

/** The titles that have the letters of the search bar in their names. */
export function SearchPage() {
  const { t } = useText();
  const text = useOutletContext<string>();
  const library = useSavedLibrary();

  // The bar opens this page, so there is nothing to look for without it.
  if (text === '') {
    return <Navigate to="/" replace />;
  }
  return (
    <Page title={t('search.title')}>
      {library && <SearchIn library={library} text={text} />}
    </Page>
  );
}

type SearchInProps = {
  library: Library;
  text: string;
};

function SearchIn({ library, text }: SearchInProps) {
  // The cards may come a moment later, but a letter never waits for them.
  const typed = useDeferredValue(text);
  const names = useMemo(() => listNames(library), [library]);
  const found = useMemo(() => findTitles(names, typed), [names, typed]);

  // Other letters find other titles, so the page starts at its top again.
  const top = useRef<HTMLDivElement>(null);
  const shown = useRef(typed);
  useLayoutEffect(() => {
    const page = top.current?.closest('main');
    if (page && shown.current !== typed) {
      shown.current = typed;
      page.scrollTop = 0;
    }
  }, [typed]);

  return (
    <div ref={top} className="flex flex-col gap-6">
      <Results found={found} text={typed} />
    </div>
  );
}

/** Nobody looks through more than this, and drawing them would slow the typing. */
const MOST = 60;

type ResultsProps = {
  found: Found[];
  text: string;
};

function Results({ found, text }: ResultsProps) {
  const { t } = useText();
  const series = found.filter((hit) => 'series' in hit);
  const movies = found.filter((hit) => !('series' in hit));

  return (
    <>
      <p role="status" className="-mt-6 max-w-2xl wrap-anywhere">
        {found.length === 0
          ? t('search.nothing', { text: text.trim() })
          : t('count.titles', { count: found.length })}
      </p>
      <Hits title={t('movies.title')} hits={movies} />
      <Hits title={t('series.title')} hits={series} />
    </>
  );
}

type HitsProps = {
  title: string;
  hits: Found[];
};

function Hits({ title, hits }: HitsProps) {
  const { t } = useText();
  const more = hits.length - MOST;

  if (hits.length === 0) {
    return null;
  }
  return (
    <Section title={title}>
      <CardGrid>
        {hits.slice(0, MOST).map((hit) => (
          <li key={keyOf(hit)}>
            <HitCard hit={hit} />
          </li>
        ))}
      </CardGrid>
      {more > 0 && <p className="text-quiet">{t('search.more', { count: more })}</p>}
    </Section>
  );
}

function HitCard({ hit }: { hit: Found }) {
  if ('set' in hit) {
    return <SetCard set={hit.set} isFromSearch />;
  }
  return 'movie' in hit ? (
    <MovieCard movie={hit.movie} isFromSearch />
  ) : (
    <SeriesCard series={hit.series} isFromSearch />
  );
}

function keyOf(hit: Found) {
  if ('set' in hit) {
    return `set ${hit.set.id}`;
  }
  return 'movie' in hit ? hit.movie.path : linkToTitle(hit.series.key);
}
