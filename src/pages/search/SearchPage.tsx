import { useDeferredValue, useLayoutEffect, useMemo, useRef } from 'react';
import type { Library } from '@/shared/bridge/library';
import { CardGrid } from '@/shared/library/cards/CardGrid';
import { MovieCard, SeriesCard, SetCard } from '@/shared/library/cards/cards';
import { useSavedLibrary } from '@/shared/library/LibraryContext';
import { linkToTitle } from '@/shared/library/titles';
import { useText } from '@/shared/text';
import { EmptyState } from '@/shared/ui/EmptyState';
import { Page } from '@/shared/ui/Page';
import { Section } from '@/shared/ui/Section';
import { TextBox } from '@/shared/ui/TextBox';
import { useKept } from '@/shared/visits/visit';
import { type Found, findTitles, listNames } from './findTitles';

export function SearchPage() {
  const { t } = useText();
  const library = useSavedLibrary();
  const hasTitles = library && library.movies.length + library.series.length > 0;

  return (
    <Page title={t('search.title')}>
      {hasTitles ? (
        <SearchIn library={library} />
      ) : (
        library !== undefined && (
          <EmptyState
            icon="search"
            title={t('search.emptyTitle')}
            text={t('search.emptyText')}
          />
        )
      )}
    </Page>
  );
}

function SearchIn({ library }: { library: Library }) {
  const { t } = useText();
  const [text, setText] = useKept('text', '');
  const box = useRef<HTMLInputElement>(null);

  // The cards may come a moment later, but a letter never waits for them.
  const typed = useDeferredValue(text);
  const names = useMemo(() => listNames(library), [library]);
  const found = useMemo(() => findTitles(names, typed), [names, typed]);

  // Who comes back to what they typed goes on from the card they pressed.
  useLayoutEffect(() => {
    if (box.current?.value === '') {
      box.current.focus({ preventScroll: true });
    }
  }, []);

  return (
    <>
      <div className="max-w-xl">
        <TextBox
          ref={box}
          type="search"
          aria-label={t('search.label')}
          placeholder={t('search.label')}
          value={text}
          onChange={(event) => setText(event.target.value)}
        />
      </div>
      {typed.trim() === '' ? (
        <EmptyState
          icon="search"
          title={t('search.hintTitle')}
          text={t('search.hintText')}
        />
      ) : (
        <Results found={found} />
      )}
    </>
  );
}

/** Nobody looks through more than this, and drawing them would slow the typing. */
const MOST = 60;

function Results({ found }: { found: Found[] }) {
  const { t } = useText();
  const series = found.filter((hit) => 'series' in hit);
  const movies = found.filter((hit) => !('series' in hit));

  return (
    <>
      <p role="status" className="-mt-2 text-info">
        {found.length === 0
          ? t('search.nothing')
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
      {more > 0 && <p className="text-info">{t('search.more', { count: more })}</p>}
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
